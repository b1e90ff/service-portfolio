import assert from 'node:assert/strict';
import { test } from 'node:test';
import * as THREE from 'three';

import { cliffRocks } from '../../public/js/world/nature.js';
import { ctxStub } from './ctx.mjs';

test('cliffRocks asks whether to avoid exactly where each pebble goes', () => {
    const parent = new THREE.Group();
    const asked = [];
    cliffRocks(ctxStub(), parent, { fn: () => 2, c: { x: .3, z: -.2 } }, 1, 1, 16, null, (x, z) => { asked.push([x, z]); });
    assert.equal(asked.length, 6);
    const pebbles = parent.children.filter((c) => Math.abs(c.position.y - .98) < 1e-9);
    assert.deepEqual(asked, pebbles.map((p) => [p.position.x, p.position.z]));
});
