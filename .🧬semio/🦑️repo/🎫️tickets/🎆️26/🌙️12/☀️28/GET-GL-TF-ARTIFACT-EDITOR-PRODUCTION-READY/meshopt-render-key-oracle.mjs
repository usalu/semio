import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {MeshoptDecoder} from "meshoptimizer";
import validator from "gltf-validator";
import {NodeIO} from "@gltf-transform/core";
const root = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures";
const vector = JSON.parse(readFileSync(`${root}/meshopt-render-key.json`, "utf8"));
const law = JSON.parse(readFileSync(`${root}/${vector.source}`, "utf8"));
await MeshoptDecoder.ready;
const source = Buffer.from(law.document.buffers[1].uri.split(",")[1], "base64");
const decoded = [];
for (const {filter, decoded: expected} of vector.cases) {
  const doc = structuredClone(law.document);
  doc.bufferViews[0].extensions.EXT_meshopt_compression.filter = filter;
  const result = await validator.validateString(JSON.stringify(doc));
  assert.equal(result.issues.numErrors, 0, JSON.stringify(result.issues.messages));
  const out = new Uint8Array(36);
  MeshoptDecoder.decodeGltfBuffer(out, 3, 12, source, "ATTRIBUTES", filter);
  assert.equal(Buffer.from(out).toString("base64"), expected);
  decoded.push([...out]);
}
assert.notDeepEqual(decoded[0], decoded[1]);
console.log(`Khronos accepted both declarations; meshoptimizer produced distinct ${decoded[0].length}-byte geometry from identical compressed bytes`);

for (const test of vector.malformed) {
  const valid = structuredClone(law.document);
  if (test.field === "buffer") {
    valid.buffers.reverse();
    valid.bufferViews[0].buffer = 1;
    valid.bufferViews[0].extensions.EXT_meshopt_compression.buffer = test.valid;
  }
  const core = valid.bufferViews[0].buffer;
  const bytes = Buffer.from(valid.buffers[core].uri.split(",")[1], "base64");
  bytes.writeFloatLE(vector.fallbackFirstFloat, 0);
  valid.buffers[core].uri = `data:application/octet-stream;base64,${bytes.toString("base64")}`;
  const broken = structuredClone(valid);
  const ext = broken.bufferViews[0].extensions.EXT_meshopt_compression;
  if (test.field === "filter") ext.filter = test.value;
  else delete ext.buffer;
  const validation = await validator.validateString(JSON.stringify(broken));
  assert.ok(validation.issues.numErrors > 0, test.field);
  const resources = Object.fromEntries(broken.buffers.map(buffer => [buffer.uri, new Uint8Array(Buffer.from(buffer.uri.split(",")[1], "base64"))]));
  const doc = await new NodeIO().readJSON({json: broken, resources});
  const positions = doc.getRoot().listMeshes()[0].listPrimitives()[0].getAttribute("POSITION").getArray();
  assert.equal(positions[0], vector.fallbackFirstFloat);
  assert.notEqual(positions[0], law.positions[0]);
}
console.log("Khronos rejected both malformed declarations; glTF Transform independently read the distinct optional core fallback");
