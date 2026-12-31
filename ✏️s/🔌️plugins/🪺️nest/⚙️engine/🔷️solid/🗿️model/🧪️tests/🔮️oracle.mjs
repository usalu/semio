import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { Matrix4, Quaternion } from "three";

test("quarter turns follow the independent Three.js breadth-first order", () => {
  const expected = JSON.parse(readFileSync(new URL("🔣️.json", import.meta.url)));
  const h = Math.SQRT1_2;
  const generators = [new Quaternion(h, 0, 0, h), new Quaternion(0, h, 0, h), new Quaternion(0, 0, h, h)];
  const rotations = [new Quaternion()];
  const matrix = q => {
    const e = new Matrix4().makeRotationFromQuaternion(q).elements;
    return [e[0], e[4], e[8], e[1], e[5], e[9], e[2], e[6], e[10]].map(v => Math.round(v) || 0);
  };
  for (let i = 0; i < rotations.length; i++) {
    for (const turn of generators) {
      const next = turn.clone().multiply(rotations[i]).normalize();
      if (!rotations.some(q => JSON.stringify(matrix(q)) === JSON.stringify(matrix(next)))) rotations.push(next);
    }
  }
  assert.deepEqual(rotations.map(matrix), expected);
});
