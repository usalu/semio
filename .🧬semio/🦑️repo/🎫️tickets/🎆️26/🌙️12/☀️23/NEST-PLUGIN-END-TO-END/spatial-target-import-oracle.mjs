import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Vector3 } from "three";
import { OBJLoader } from "three/addons/loaders/OBJLoader.js";
import { STLLoader } from "three/addons/loaders/STLLoader.js";

const fixtureFile = process.argv[2];
const data = JSON.parse(readFileSync(fixtureFile, "utf8"));
for (const test of data.cases) {
  const geometries = [];
  if (test.format === "obj") {
    new OBJLoader().parse(test.content).traverse(node => { if (node.isMesh) geometries.push(node.geometry); });
  } else {
    const source = test.encoding === "base64" ? Uint8Array.from(Buffer.from(test.content, "base64")).buffer : test.content;
    geometries.push(new STLLoader().parse(source));
  }
  const triangles = [];
  for (const geometry of geometries) {
    const position = geometry.getAttribute("position");
    const corner = index => new Vector3().fromBufferAttribute(position, geometry.index ? geometry.index.getX(index) : index).multiplyScalar(data.scale);
    for (let index = 0; index < (geometry.index?.count ?? position.count); index += 3) {
      triangles.push([corner(index), corner(index + 1), corner(index + 2)]);
    }
  }
  const edges = new Map();
  const stamp = point => point.toArray().join(",");
  const origin = triangles[0][0];
  const min = origin.clone(), max = origin.clone();
  let volume = 0;
  for (const triangle of triangles) {
    for (let edge = 0; edge < 3; edge++) {
      const a = stamp(triangle[edge]), b = stamp(triangle[(edge + 1) % 3]);
      const pair = [a, b].sort().join(":");
      const [forward, backward] = edges.get(pair) ?? [0, 0];
      edges.set(pair, a < b ? [forward + 1, backward] : [forward, backward + 1]);
    }
    const [a,b,c] = triangle.map(point => {
      min.min(point); max.max(point);
      return point.clone().sub(origin);
    });
    volume += a.dot(b.cross(c)) / 6;
  }
  const closed = [...edges.values()].every(([forward, backward]) => forward === 1 && backward === 1);
  assert.equal(closed && Math.abs(volume) > 1e-10, test.accepted, test.name);
  if (test.accepted) {
    assert.deepEqual(min.toArray(), data.expectedMin);
    assert.deepEqual(max.toArray(), data.expectedMax);
    assert(Math.abs(Math.abs(volume) - data.expectedVolume) < 1e-10);
  }
}
console.log("Three.js STL and OBJ loaders independently confirm all target fixtures.");
