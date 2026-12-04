// 🧊 Parse the browser GLB with Three.js and independently verify a closed oriented box.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";

const scenario = JSON.parse(readFileSync(new URL("./process-actions-machines-closed-glb.json", import.meta.url)));
const selected = scenario.find(step => step.files);
assert.ok(selected);
const bytes = readFileSync(new URL(selected.files.paths[0], import.meta.url));
const gltf = await new GLTFLoader().parseAsync(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength), "");
const mesh = gltf.scene.children[0];
const p = mesh.geometry.attributes.position, indices = mesh.geometry.index;
assert.equal(p.count, 8);
assert.equal(indices.count, 36);
const edges = new Map();
let volume = 0;
const xyz = i => [p.getX(i), p.getY(i), p.getZ(i)];
for (let i = 0; i < indices.count; i += 3) {
  const [ia, ib, ic] = [indices.getX(i), indices.getX(i+1), indices.getX(i+2)];
  const [a, b, c] = [xyz(ia), xyz(ib), xyz(ic)];
  for (const [u, v] of [[ia, ib], [ib, ic], [ic, ia]]) {
    const key = `${Math.min(u, v)}:${Math.max(u, v)}`, pair = edges.get(key) || [];
    pair.push(u < v ? 1 : -1); edges.set(key, pair);
  }
  volume += (a[0]*(b[1]*c[2]-b[2]*c[1]) + a[1]*(b[2]*c[0]-b[0]*c[2]) + a[2]*(b[0]*c[1]-b[1]*c[0]))/6;
}
assert.equal(edges.size, 18);
for (const pair of edges.values()) assert.deepEqual(pair.sort(), [-1, 1]);
assert.ok(Math.abs(volume - 0.045*0.045*0.02) < 1e-10);
const placement = scenario.find(step => step.name.includes("adds one step"));
for (const assertion of ["Number.isFinite(b.vol)", "Number.isFinite(a.vol)", "!a.preview", "a.vol<b.vol*(1-1e-5)"]) assert.ok(placement.js.includes(assertion));
assert.ok(scenario.some(step => step.name.includes("GLB stock") && step.js.includes("0.0000405")));
