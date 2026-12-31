import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import validator from "gltf-validator";
const data = readFileSync(new URL("./🗑️generated/dual-glb.glb", import.meta.url));
const result = await validator.validateBytes(new Uint8Array(data), { maxIssues: 100 });
assert.equal(result.issues.numErrors, 0, JSON.stringify(result.issues.messages));
const jsonLength = data.readUInt32LE(12);
const document = JSON.parse(data.subarray(20,20+jsonLength).toString("utf8"));
const binaryStart = 20+jsonLength+8;
const fixture = JSON.parse(readFileSync(new URL("../../../../../../../🧰️framework/🔨️modules/🏗️mesh-engine/🚪️io/💾️binary/🧊️stream/🧪️tests/🧫️dual-attachment.json", import.meta.url), "utf8"));
const read = (name: string) => { const view = document.bufferViews[document.extensions[name].bufferView]; return { view, bytes: data.subarray(binaryStart+view.byteOffset,binaryStart+view.byteOffset+view.byteLength) }; };
const first=read(fixture.firstName), second=read(fixture.secondName);
assert.deepEqual([...first.bytes],fixture.first); assert.deepEqual([...second.bytes],fixture.second);
assert.equal(second.view.byteOffset,(first.view.byteOffset+first.view.byteLength+3)&~3);
for (const byte of data.subarray(binaryStart+first.view.byteOffset+first.view.byteLength,binaryStart+second.view.byteOffset)) assert.equal(byte,0);
console.log("PASS glTF Validator and independent attachment extents");


const tetra = readFileSync(new URL("./🗑️generated/tetra-linework.glb", import.meta.url));
const tetraVerdict = await validator.validateBytes(new Uint8Array(tetra), { maxIssues: 100 });
assert.equal(tetraVerdict.issues.numErrors, 0, JSON.stringify(tetraVerdict.issues.messages));
const length = tetra.readUInt32LE(12);
const tetraJson = JSON.parse(tetra.subarray(20, 20 + length).toString("utf8"));
const readTetra = (name: string) => {
  const view = tetraJson.bufferViews[tetraJson.extensions[name].bufferView];
  return tetra.subarray(28 + length + view.byteOffset, 28 + length + view.byteOffset + view.byteLength);
};
const caseRoot = new URL("../../../../../../../✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid/", import.meta.url);
const { expected, sourceId } = JSON.parse(readFileSync(new URL("🔣️.json", caseRoot), "utf8"));
const original = readTetra("SEMIO_brep");
assert.equal(original.subarray(0, 7).toString("hex"), "53425250010202");
const idLength = original.readUInt16LE(7);
assert.equal(original.subarray(13, 13 + idLength).toString("utf8"), sourceId);
assert.equal(original.readUInt32LE(9), original.length - 13 - idLength);
assert.deepEqual(original.subarray(13 + idLength), readFileSync(new URL("🎒️.pack.semio", caseRoot)));
const { version, edges } = JSON.parse(readTetra("SEMIO_brep_topology").toString("utf8"));
assert.equal(version, 1);
const corners: number[][] = expected.previewVerticesMetresYUp;
const vertex = (point: number[]) => corners.findIndex(corner => corner.every((value, axis) => Math.abs(value - point[axis]!) < 1e-12));
const unique = new Set<string>();
for (const { curve: { kind, origin, direction, range } } of edges) {
  assert.equal(kind, "line");
  assert.deepEqual(range, [0, 1]);
  const a = vertex(origin), b = vertex(origin.map((value: number, axis: number) => value + direction[axis]));
  assert.ok(a >= 0 && b >= 0 && a !== b);
  unique.add([a, b].sort().join("."));
}
assert.equal(edges.length, 6);
assert.equal(unique.size, 6);
console.log("PASS exact tetrahedron carrier and all six displayed edges");

const planar = JSON.parse(readFileSync(new URL("./🗑️generated/planar-lines.json", import.meta.url), "utf8"));
assert.equal(planar.version, 1);
const planarPairs = new Set<string>();
for (const { curve: { kind, origin, direction, range } } of planar.edges) {
  assert.equal(kind, "line");
  assert.deepEqual(range, [0, 1]);
  const a = vertex(origin), b = vertex(origin.map((v: number, i: number) => v + direction[i]));
  assert.ok(a >= 0 && a < 3 && b >= 0 && b < 3 && a !== b);
  planarPairs.add([a, b].sort().join("."));
}
assert.deepEqual([...planarPairs].sort(), ["0.1", "0.2", "1.2"]);
console.log("PASS independently decoded planar linework");
