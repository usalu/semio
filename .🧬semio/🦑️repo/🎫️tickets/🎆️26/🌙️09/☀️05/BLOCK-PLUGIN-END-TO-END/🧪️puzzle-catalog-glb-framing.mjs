import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { validateBytes } from "gltf-validator";

const { bundle } = JSON.parse(readFileSync("✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json", "utf8"));
const vertices = bundle.mesh.vertices;
const binary = Buffer.alloc(vertices.length * 4);
vertices.forEach((value, index) => binary.writeFloatLE(value, index * 4));
const gltf = {
  asset: { version: "2.0" },
  scene: 0,
  scenes: [{ nodes: [0] }],
  nodes: [{ mesh: 0 }],
  meshes: [{ primitives: [{ attributes: { POSITION: 0 } }] }],
  accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3", min: [0, 0, 0], max: [1, 1, 0] }],
  bufferViews: [{ buffer: 0, byteLength: binary.length, target: 34962 }],
  buffers: [{ byteLength: binary.length }],
};
const json = JSON.stringify(gltf);
const text = Buffer.from(json.padEnd(Math.ceil(json.length / 4) * 4));
function chunk(type, body, size = body.length) {
  const header = Buffer.alloc(8);
  header.writeUInt32LE(size);
  header.write(type, 4);
  return Buffer.concat([header, body]);
}
const head = chunk("JSON", text);
const bin = chunk("BIN", binary);
const extension = chunk("TEST", Buffer.from("abcd"));
const content = new Map([
  ["original", [head, bin]],
  ["extension-chunk", [head, bin, extension]],
  ["partial-header", [head, bin, extension.subarray(0, 4)]],
  ["partial-bin", [head, bin.subarray(0, -1)]],
  ["unaligned-bin", [head, chunk("BIN", binary, binary.length - 1)]],
  ["duplicate-json", [head, chunk("JSON", binary)]],
  ["duplicate-bin", [head, bin, bin]],
  ["late-bin", [head, extension, bin]],
]);
for (const law of bundle.glbFraming) {
  const body = Buffer.concat(content.get(law.case));
  const container = Buffer.alloc(12);
  container.write("glTF");
  container.writeUInt32LE(2, 4);
  container.writeUInt32LE(container.length + body.length, 8);
  const assessment = await validateBytes(Buffer.concat([container, body]), { maxIssues: 20 });
  const errors = assessment.issues.messages.filter((issue) => issue.severity === 0);
  assert.equal(assessment.issues.numErrors === 0, law.accepted, JSON.stringify({ fixture: law.case, errors }));
  console.log(law.case, law.accepted ? "accepted" : errors.map((issue) => issue.code).join(", "));
}
