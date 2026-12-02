import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import * as THREE from 'three';

import { ISLANDS, cameraState } from '../../public/js/world/camera.js';
import { mini } from '../../public/js/world/scenes.js';
import { ctxStub } from './ctx.mjs';

const TUFT_PAD = .12;
const BESIDE = .3;

function modelOf(path) {
    const buf = readFileSync(new URL(`../../public/models/${path}.glb`, import.meta.url));
    const binary = 28 + buf.readUInt32LE(12);
    const gltf = JSON.parse(buf.subarray(20, binary - 8));
    const accessor = gltf.accessors[gltf.meshes[0].primitives[0].attributes.POSITION];
    const view = gltf.bufferViews[accessor.bufferView];
    const start = binary + (view.byteOffset ?? 0) + (accessor.byteOffset ?? 0);
    const vertices = Array.from({ length: accessor.count }, (_, i) => {
        const at = start + i * (view.byteStride ?? 12);
        return [buf.readFloatLE(at), buf.readFloatLE(at + 8)];
    });
    const { min, max } = accessor;
    return { x0: min[0], x1: max[0], z0: min[2], z1: max[2], vertices };
}

function footOutline({ x, z, ry, s }, { vertices }) {
    const cos = Math.cos(ry);
    const sin = Math.sin(ry);
    return vertices.map(([vx, vz]) => [x + s * (vx * cos + vz * sin), z + s * (vz * cos - vx * sin)]);
}

function separated(a, b) {
    for (let i = 0; i < 360; i++) {
        const angle = i * Math.PI / 180;
        const project = ([x, z]) => x * Math.cos(angle) + z * Math.sin(angle);
        if (Math.max(...a.map(project)) < Math.min(...b.map(project))) return true;
    }
    return false;
}

function build(motif) {
    globalThis.document = {
        fonts: { load: () => new Promise(() => {}) },
        createElement: () => ({}),
    };
    const world = new THREE.Group();
    const placed = [];
    const ctx = {
        ...ctxStub(world),
        world,
        glowKit: { halo: new THREE.SpriteMaterial(), texture: null },
        place: (path, x, y, z, ry, s, parent) => {
            const slot = new THREE.Group();
            slot.position.set(x, y, z);
            parent.add(slot);
            placed.push({ path, x, y, z, ry, s });
            return slot;
        },
        glowSpot: () => ({}),
        wags: [],
        onFrame: () => {},
        track: () => {},
    };
    const { pos: [x, y, z], ...island } = ISLANDS[motif];
    const isl = mini(ctx, { ...island, x, y, z, motif, labels: [] });
    isl.group.updateMatrixWorld(true);
    return { g: isl.group, levels: isl.levels, level: isl.levels[0], top: isl.levels[0].top, placed };
}

const contact = () => build('contact');

const rocksOf = (g) => g.children.filter((c) => c.isMesh && c.geometry.type === 'IcosahedronGeometry');
const pebblesAt = (g, top) => rocksOf(g).filter((c) => Math.abs(c.position.y - (top - .02)) < 1e-9);

function planksOf(g) {
    const pier = g.children.find((c) => c.isGroup && c.children.some((m) => m.geometry.parameters.width === .6));
    return pier.children.filter((m) => m.geometry.parameters.width === .6).map((plank) => {
        const { width, depth } = plank.geometry.parameters;
        const x = pier.position.x + plank.position.x;
        const z = pier.position.z + plank.position.z;
        return { x0: x - width / 2, x1: x + width / 2, z0: z - depth / 2, z1: z + depth / 2 };
    });
}

function deckOf(g) {
    const planks = planksOf(g);
    return {
        x0: Math.min(...planks.map((p) => p.x0)),
        x1: Math.max(...planks.map((p) => p.x1)),
        z0: Math.min(...planks.map((p) => p.z0)),
        z1: Math.max(...planks.map((p) => p.z1)),
    };
}

function onIsland({ fn, c }, x, z) {
    return Math.hypot(x - c.x, z - c.z) < fn(Math.atan2(z - c.z, x - c.x));
}

function overlaps(a, b) {
    return a.x0 < b.x1 && a.x1 > b.x0 && a.z0 < b.z1 && a.z1 > b.z0;
}

function footCorners(stone, { x0, x1, z0, z1 }) {
    return footOutline(stone, { vertices: [[x0, z0], [x0, z1], [x1, z0], [x1, z1]] });
}

function footBox(stone, foot) {
    const corners = footCorners(stone, foot);
    const xs = corners.map(([x]) => x);
    const zs = corners.map(([, z]) => z);
    return { x0: Math.min(...xs), x1: Math.max(...xs), z0: Math.min(...zs), z1: Math.max(...zs) };
}

function pebbleBox(mesh) {
    mesh.geometry.computeBoundingBox();
    const b = mesh.geometry.boundingBox;
    const { position: p, scale: s } = mesh;
    return { x0: p.x + b.min.x * s.x, x1: p.x + b.max.x * s.x, z0: p.z + b.min.z * s.z, z1: p.z + b.max.z * s.z };
}

test('the mailbox opening faces the viewer', () => {
    const { g } = contact();
    const box = g.userData.mailbox;
    assert.equal(box.rotation.y, 0);
    const opening = box.children.find((c) => c.geometry.parameters.depth === .02);
    const { yaw } = cameraState('contact', { width: 1440, height: 900 });
    const towardsViewer = new THREE.Vector3(Math.sin(yaw), 0, Math.cos(yaw));
    const offset = opening.getWorldPosition(new THREE.Vector3()).sub(box.getWorldPosition(new THREE.Vector3()));
    assert.ok(offset.dot(towardsViewer) > .2);
});

test('the reserve covers the planks of the pier over the island', () => {
    const { g, level } = contact();
    const corners = planksOf(g).flatMap((p) => [p.x0, p.x1].flatMap((x) => [p.z0, p.z1].map((z) => [x, z])));
    const over = corners.filter(([x, z]) => onIsland(level, x, z));
    assert.ok(over.length > 4 && over.length < corners.length);
    for (const [x, z] of over) {
        assert.ok(g.userData.occ.some((c) => Math.hypot(x - c.x, z - c.z) < c.r + TUFT_PAD), `${x},${z}`);
    }
});

test('the reserve of the pier leaves the island beside it free', () => {
    const { g } = contact();
    const deck = deckOf(g);
    const pierCircles = g.userData.occ.filter((c) => c.x > deck.x0 && c.x < deck.x1 && c.z > deck.z0 && c.z < deck.z1);
    assert.ok(pierCircles.length > 0);
    for (const c of pierCircles) assert.ok(c.x - c.r > deck.x0 - BESIDE && c.x + c.r < deck.x1 + BESIDE, `${c.x},${c.z} r ${c.r}`);
});

test('the reserve of the pier keeps the flower beside it', () => {
    const { g, placed } = contact();
    const deck = deckOf(g);
    const beside = (p) => p.x > deck.x0 - BESIDE && p.x < deck.x1 + BESIDE && p.z > deck.z0 && p.z < deck.z1;
    assert.ok(placed.some((p) => p.path.startsWith('nature/flower') && beside(p)));
});

test('no grass grows into the pier', () => {
    const { g, placed } = contact();
    const deck = deckOf(g);
    const grass = placed.filter((p) => p.path.startsWith('nature/grass'));
    assert.ok(grass.length > 0);
    for (const tuft of grass) assert.ok(!overlaps(footBox(tuft, modelOf(tuft.path)), deck), `${tuft.x},${tuft.z}`);
});

test('the path stones lie on the island', () => {
    const { level, placed } = contact();
    const foot = modelOf('nature/path_stone');
    const stones = placed.filter((p) => p.path === 'nature/path_stone');
    assert.equal(stones.length, 2);
    for (const stone of stones) for (const [x, z] of footCorners(stone, foot)) assert.ok(onIsland(level, x, z), `${x},${z}`);
});

test('the path stones lie apart', () => {
    const { placed } = contact();
    const model = modelOf('nature/path_stone');
    const stones = placed.filter((p) => p.path === 'nature/path_stone');
    assert.equal(stones.length, 2);
    const [a, b] = stones.map((stone) => footOutline(stone, model));
    assert.ok(separated(a, b));
});

test('no loose stone lies on the pier', () => {
    const { g, top, placed } = contact();
    const deck = deckOf(g);
    const foot = modelOf('nature/path_stone');
    const stones = placed.filter((p) => p.path === 'nature/path_stone');
    assert.equal(stones.length, 2);
    for (const stone of stones) assert.ok(!overlaps(footBox(stone, foot), deck), `stone ${stone.x},${stone.z}`);
    const pebbles = pebblesAt(g, top);
    assert.ok(pebbles.length > 0);
    for (const pebble of pebbles) assert.ok(!overlaps(pebbleBox(pebble), deck), `pebble ${pebble.position.x},${pebble.position.z}`);
});

for (const [motif, boulders, pebbles] of [['projects', 24, [6, 3]], ['about', 24, [6, 3]], ['experience', 16, [6]], ['contact', 16, [5]]]) {
    test(`the ${motif} island keeps its boulders and pebbles`, () => {
        const { g, levels } = build(motif);
        const found = levels.map((l) => pebblesAt(g, l.top).length);
        assert.deepEqual(found, pebbles);
        assert.equal(rocksOf(g).length, boulders + pebbles.reduce((a, b) => a + b));
    });
}

for (const [motif, expected] of [
    ['projects', [[0, 1.76, .2], [.12, 1.21, -.4]]],
    ['about', [[0, 2, .2], [.12, 1.375, -.4]]],
    ['experience', [[-.55, .3, .6], [-.8, -.1, 1.1], [0, 1.6, .2], [.12, 1.1, -.4]]],
    ['contact', [[-.62, 1.27, .2], [-.7, .67, -.4]]],
]) {
    test(`the path stones of the ${motif} island stay in place`, () => {
        const stones = build(motif).placed.filter((p) => p.path === 'nature/path_stone');
        assert.deepEqual(stones.map((s) => [s.x, s.z, s.ry].map((n) => +n.toFixed(3))), expected);
    });
}
