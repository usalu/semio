import assert from "node:assert/strict";
import { posix } from "node:path";
import { NodeIO } from "@gltf-transform/core";
import { toByteArray } from "base64-js";
import { strToU8, unzipSync, zipSync } from "fflate";
import { validateBytes } from "gltf-validator";

const fixture = await Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures/package-buffers.json").json();
const payload = new Uint8Array(fixture.positions.length * 4);
const floatBytes = new DataView(payload.buffer);
fixture.positions.forEach((value: number, index: number) => floatBytes.setFloat32(index * 4, value, true));

const resolveResource = (uri: string) => {
  const resolved = posix.join(posix.dirname(fixture.manifest), decodeURIComponent(uri));
  assert.equal(resolved, fixture.sidecar);
  return payload;
};
const input = new TextEncoder().encode(JSON.stringify(fixture.document));
const report = await validateBytes(input, { format: "gltf", externalResourceFunction: async uri => resolveResource(uri) });
assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));

const resources = Object.fromEntries(fixture.document.buffers.map(({ uri }: { uri: string }) => [uri, resolveResource(uri)]));
const root = (await new NodeIO().readJSON({ json: fixture.document, resources })).getRoot();
const primitives = root.listMeshes().flatMap(mesh => mesh.listPrimitives());
assert.equal(primitives.length, 2);
for (const primitive of primitives) {
  assert.deepEqual(Array.from(primitive.getAttribute("POSITION")?.getArray() ?? []), fixture.positions);
}
console.log("Both primitives resolved the same packaged position bytes.");

const chunks = await Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures/glb-chunks.json").json();
const json = new TextEncoder().encode(JSON.stringify(chunks.document));
const jsonSize = Math.ceil(json.length / 4) * 4;
const binSize = Math.ceil(chunks.bin.length / 4) * 4;
const glb = new Uint8Array(12 + 8 + jsonSize + 8 + binSize);
const glbView = new DataView(glb.buffer);
glbView.setUint32(0, 0x46546c67, true);
glbView.setUint32(4, 2, true);
glbView.setUint32(8, glb.length, true);
glbView.setUint32(12, jsonSize, true);
glbView.setUint32(16, 0x4e4f534a, true);
glb.fill(0x20, 20, 20 + jsonSize);
glb.set(json, 20);
glbView.setUint32(20 + jsonSize, binSize, true);
glbView.setUint32(24 + jsonSize, 0x004e4942, true);
glb.set(chunks.bin, 28 + jsonSize);

const valid = await validateBytes(glb, { format: "glb" });
assert.equal(valid.issues.numErrors, 0, JSON.stringify(valid.issues.messages));
for (const length of chunks.invalidTrailingHeaderLengths) {
  const truncated = new Uint8Array(glb.length + length);
  truncated.set(glb);
  new DataView(truncated.buffer).setUint32(8, truncated.length, true);
  const invalid = await validateBytes(truncated, { format: "glb" });
  assert.ok(invalid.issues.numErrors > 0, `accepted a ${length}-byte incomplete GLB chunk header`);
}
console.log("Khronos accepted the complete GLB and rejected all seven incomplete chunk headers.");

const budgetCases = await Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🧪️tests/🧫️fixtures/📂️natural/pick-budget.json").json();
for (const { payload, remaining, decoded } of budgetCases) {
  const bytes = payload.startsWith("data:") ? toByteArray(payload.split(";base64,")[1]) : strToU8(payload);
  assert.deepEqual(bytes.length <= remaining ? Array.from(bytes) : null, decoded);
}
console.log("An independent decoder matched all seven pick budget cases.");

const zipLimit = await Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures/package-zip-limit.json").json();
for (const { directories, accepted } of zipLimit.cases) {
  const entries = Object.fromEntries(Array.from({ length: directories }, (_, index) => [`directory-${index}/`, new Uint8Array()]));
  entries[zipLimit.manifest] = strToU8(JSON.stringify(zipLimit.document));
  const recorded = Object.keys(unzipSync(zipSync(entries))).length;
  assert.equal(recorded, directories + 1);
  assert.equal(recorded <= zipLimit.maximumRecords, accepted);
}
console.log("An independent ZIP reader matched the package directory boundary cases.");

const invalidModel = new Uint8Array(await Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🧪️tests/🧫️fixtures/📂️natural/invalid.gltf").arrayBuffer());
const invalidReport = await validateBytes(invalidModel, { format: "gltf" });
assert.ok(invalidReport.issues.numErrors > 0);
