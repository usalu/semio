import { readFile } from "node:fs/promises";
import { STLLoader } from "three/addons/loaders/STLLoader.js";
import assert from "node:assert/strict";
const fixture = JSON.parse(await readFile("✏️s/🔌️plugins/🧩️puzzle/🔨️modules/🧩️assembly/🧪️tests/🧫️fixtures/glb-stl-pump.json", "utf8"));
const glb = Buffer.from(fixture.glbHex, "hex");
const size = glb.readUInt32LE(12);
const document = JSON.parse(glb.subarray(20, 20 + size).toString());
const bin = 28 + size;
const primitive = document.meshes[0].primitives[0];
const accessor = document.accessors[primitive.attributes.POSITION];
const view = document.bufferViews[accessor.bufferView];
const index = document.accessors[primitive.indices];
const iview = document.bufferViews[index.bufferView];
const expected = [];
for (let i = 0; i < index.count; i++) {
  const vertex = glb.readUInt16LE(bin + (iview.byteOffset ?? 0) + (index.byteOffset ?? 0) + i * 2);
  const offset = bin + (view.byteOffset ?? 0) + (accessor.byteOffset ?? 0) + vertex * 12;
  const [x, y, z] = [0, 4, 8].map(n => glb.readFloatLE(offset + n));
  expected.push(x * fixture.unitsPerMetre, -z * fixture.unitsPerMetre, y * fixture.unitsPerMetre);
}
const stl = Buffer.from(fixture.expectedStlHex, "hex");
const geometry = new STLLoader().parse(stl.buffer.slice(stl.byteOffset, stl.byteOffset + stl.byteLength));
const actual = Array.from(geometry.getAttribute("position").array).map(n => n === 0 ? 0 : n);
const one = expected.map(n => n === 0 ? 0 : n);
assert.deepEqual(actual, [...one, ...one]);
assert.deepEqual(Array.from(geometry.getAttribute("normal").array), Array(6).fill([0,-1,0]).flat());
assert.equal(stl.readUInt32LE(80), fixture.faceCount);
console.log("Three STLLoader GLB-to-STL fixture oracle passed", fixture.faceCount, "faces");
