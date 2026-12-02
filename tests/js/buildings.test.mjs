import assert from 'node:assert/strict';
import { test } from 'node:test';
import * as THREE from 'three';

import { mailbox, mast } from '../../public/js/world/buildings.js';
import { ctxStub } from './ctx.mjs';

function build() {
    const ctx = ctxStub();
    const scene = new THREE.Group();
    const group = mast(ctx, scene, 0, 0, 0);
    scene.updateMatrixWorld(true);
    return { group, beacon: ctx.blinkers[0].m };
}

function struts(group) {
    const position = lattice(group).geometry.attributes.position;
    const corners = Array.from({ length: position.count }, (_, i) => new THREE.Vector3().fromBufferAttribute(position, i));
    return Array.from({ length: corners.length / BOX_VERTICES }, (_, i) => {
        const box = corners.slice(i * BOX_VERTICES, (i + 1) * BOX_VERTICES);
        const line = new THREE.Line3(middle(box.slice(12, 16)), middle(box.slice(8, 12)));
        line.width = Math.min(box[8].distanceTo(box[9]), box[8].distanceTo(box[10]));
        return line;
    });
}

const BOX_VERTICES = 24;

const meshes = (group) => group.children.filter((c) => c.isMesh);

const lattice = (group) => meshes(group).find((c) => c.geometry.attributes.position.count > 10 * BOX_VERTICES);

const middle = (points) => points.reduce((sum, p) => sum.add(p), new THREE.Vector3()).divideScalar(points.length);

const LEGS = 4;
const RINGS = 20;
const DIAGONALS = 20;

const point = (v) => v.toArray().map((n) => Math.round(n * 1e6)).join();

const boxOf = (o) => new THREE.Box3().setFromObject(o);

function assertSquareOnAxis(box) {
    const half = box.max.x;
    for (const side of [box.max.z, -box.min.x, -box.min.z]) assert.ok(Math.abs(side - half) < 1e-6);
    return half;
}

test('legs narrow towards the top and every brace ends on a leg', () => {
    const { group } = build();
    const all = struts(group);
    assert.equal(all.length, LEGS + RINGS + DIAGONALS + 1);
    const legs = all.slice(0, LEGS);
    for (const leg of legs) assert.ok(Math.hypot(leg.end.x, leg.end.z) < Math.hypot(leg.start.x, leg.start.z) / 2);
    for (const brace of all.slice(LEGS)) {
        assert.ok(brace.distance() > .05);
        for (const end of [brace.start, brace.end]) {
            const gap = Math.min(...legs.map((leg) => leg.closestPointToPoint(end, true, new THREE.Vector3()).distanceTo(end)));
            assert.ok(gap < 1e-6, `brace ends ${gap.toFixed(3)} away from the nearest leg`);
        }
    }
});

test('rings close at every level below the top and diagonals zigzag', () => {
    const braces = struts(build().group).slice(LEGS, -1);
    const rings = braces.filter((b) => Math.abs(b.start.y - b.end.y) < 1e-6);
    const diagonals = braces.filter((b) => Math.abs(b.start.y - b.end.y) > .1);
    assert.equal(rings.length, RINGS);
    assert.equal(diagonals.length, DIAGONALS);
    assert.equal(new Set(rings.map((b) => point(b.start))).size, RINGS);
    assert.equal(new Set(diagonals.map((b) => point(b.start))).size, DIAGONALS);
    rings.forEach((b, i) => assert.equal(point(b.end), point(rings[i - i % LEGS + (i + 1) % LEGS].start)));
    assert.ok(Math.abs(diagonals.at(-1).end.y - struts(build().group)[0].end.y) < 1e-6);
    for (const { start, end } of diagonals) assert.equal((start.x * end.x < 0) + (start.z * end.z < 0), 1);
    diagonals.slice(LEGS).forEach((b, i) => assert.equal(point(b.start), point(diagonals[i].end)));
});

test('every strut is thin but has thickness', () => {
    for (const b of struts(build().group)) assert.ok(b.width > .02 && b.width < .06);
});

test('plate, rod and beacon stand on the mast axis and touch', () => {
    const { group, beacon } = build();
    const [plate, rod] = meshes(group).filter((c) => c !== beacon && c.position.y > 1);
    const { x, y: legTop } = struts(group)[0].end;
    const chain = [plate, rod, beacon];
    for (const part of chain) assert.deepEqual([part.position.x, part.position.z], [0, 0]);
    const [p, r, b] = chain.map(boxOf);
    assert.ok(p.min.y < legTop && p.max.y > legTop && assertSquareOnAxis(p) >= Math.abs(x));
    assert.ok(r.max.x > .01 && r.max.x < .03);
    assert.ok(p.max.x < .15 && b.max.x < .1);
    assert.ok(r.min.y <= p.max.y && r.max.y > p.max.y);
    assert.ok(b.min.y < r.max.y && b.max.y > r.max.y);
});

test('the legs stand in the base plate', () => {
    const { group } = build();
    const feet = struts(group).slice(0, LEGS).map((leg) => leg.start);
    const plate = boxOf(meshes(group).find((c) => c.position.y < 1 && c !== lattice(group)));
    const half = assertSquareOnAxis(plate);
    assert.ok(plate.min.y >= 0 && half < .4);
    for (const foot of feet) {
        assert.ok(plate.min.y < foot.y && plate.max.y > foot.y - 1e-6);
        assert.ok(half > Math.max(Math.abs(foot.x), Math.abs(foot.z)));
    }
});

test('lattice, plate and rod share one material', () => {
    const { group, beacon } = build();
    const shared = new Set(meshes(group).filter((c) => c === lattice(group) || (c !== beacon && c.position.y > 1)).map((c) => c.material));
    assert.equal(shared.size, 1);
    assert.ok(meshes(group).every((c) => !c.isInstancedMesh));
});

test('the dish sits centred in front of the mast on its mount and opens away from it', () => {
    const { group, beacon } = build();
    const dish = group.children.find((c) => c.isGroup);
    const [arm, bowl, feed, horn] = dish.children;
    const mount = struts(group).at(-1);
    const centre = mount.getCenter(new THREE.Vector3());
    assert.equal(dish.position.x, 0);
    const top = struts(group)[0].end.y;
    assert.ok(boxOf(bowl).max.y > top && boxOf(bowl).max.y < top + .1);
    assert.equal(bowl.material.side, THREE.DoubleSide);
    assert.ok(!bowl.receiveShadow);
    assert.ok(Math.abs(centre.x) < 1e-6 && Math.abs(mount.start.y - mount.end.y) < 1e-6);
    assert.ok(arm.worldToLocal(centre.clone()).length() < .09);
    const axis = new THREE.Vector3(0, 1, 0).applyQuaternion(dish.quaternion);
    assert.ok(axis.z > .9 && axis.y > 0 && dish.position.z > 0);
    for (const part of dish.children) assert.deepEqual([part.position.x, part.position.z], [0, 0]);
    assert.ok(arm.geometry.parameters.radiusTop > .02);
    for (const part of [arm, feed, horn]) assert.ok(boxOf(part).max.x < .06);
    const parts = [arm, bowl, feed, horn].map((part) => { part.geometry.computeBoundingBox(); return part.geometry.boundingBox.clone().translate(part.position); });
    for (let i = 1; i < parts.length; i++) assert.ok(parts[i - 1].intersectsBox(parts[i]));
    const depth = parts[1].max.y - parts[1].min.y;
    assert.ok(parts[1].max.x > .25 && parts[1].max.x < .35 && depth > .1 && depth < .2);
    const rim = bowl.geometry.attributes.position;
    const radiusAt = (high) => Math.max(...Array.from({ length: rim.count }, (_, i) => i)
        .filter((i) => (rim.getY(i) > .1) === high).map((i) => Math.hypot(rim.getX(i), rim.getZ(i))));
    assert.ok(radiusAt(true) > radiusAt(false));
    assert.ok(boxOf(bowl).min.z > mount.start.z);
    assert.ok(boxOf(bowl).max.y < beacon.position.y && bowl.geometry.parameters.segments >= 12);
});

const MAILBOX = {
    post: { x: [-.04, .04], y: [0, .7], z: [-.04, .04], color: '7a5236' },
    body: { x: [-.13, .13], y: [.69, .95], z: [-.2, .2], color: 'b8913d' },
    roof: { x: [-.13, .13], y: [.95, 1.08], z: [-.2, .2], color: 'b8913d' },
    opening: { x: [-.1, .1], y: [.73, .91], z: [.195, .215], color: '2b1d14' },
    shelf: { x: [-.12, .12], y: [.69, .71], z: [.2, .3], color: 'b8913d' },
    letter: { x: [-.06, .06], y: [.715, .725], z: [.2, .34], color: 'fbf2dc' },
    flag: { x: [.135, .165], y: [.875, .925], z: [-.05, .15], color: 'c0392b' },
};

function extent(part) {
    const { min, max } = boxOf(part);
    const span = (axis) => [min[axis], max[axis]].map((n) => +n.toFixed(4) + 0);
    return { x: span('x'), y: span('y'), z: span('z'), color: part.material.color.getHexString() };
}

test('the mailbox opens towards +z with its ends closed and the flag on a long side', () => {
    const m = mailbox(ctxStub(), new THREE.Group(), 0, 0, 0);
    assert.deepEqual(m.children.map(extent), Object.values(MAILBOX));
    const [, , roof, , , , flag] = m.children;
    assert.equal(m.userData.flag, flag);
    assert.deepEqual({ ...roof.geometry.parameters }, {
        radiusTop: .13, radiusBottom: .13, height: .4, radialSegments: 12, heightSegments: 1,
        openEnded: false, thetaStart: Math.PI / 2, thetaLength: Math.PI,
    });
    flag.rotation.x = -1.2;
    assert.ok(boxOf(flag).max.y > MAILBOX.flag.y[1] + .1);
});
