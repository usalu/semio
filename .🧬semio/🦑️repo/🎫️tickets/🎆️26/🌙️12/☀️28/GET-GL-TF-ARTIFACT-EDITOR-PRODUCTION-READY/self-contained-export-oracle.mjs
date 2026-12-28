import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { NodeIO } from "@gltf-transform/core";
import { validateBytes } from "gltf-validator";
import base64 from "base64-js";

const law = JSON.parse(await readFile(process.argv[2], "utf8"));
const saved = structuredClone(law.document);
const resources = Object.fromEntries(law.document.buffers.map((buffer, index) =>
  [buffer.uri, Uint8Array.from(law.buffers[index])]));
const io = new NodeIO();
const original = await io.readJSON({ json: structuredClone(law.document), resources });
const originalPrimitive = original.getRoot().listMeshes()[0].listPrimitives()[0];
assert.deepEqual([...originalPrimitive.getAttribute("POSITION").getArray()], [0, 1, 0]);
assert.deepEqual([...originalPrimitive.getAttribute("COLOR_0").getArray()], law.buffers[1]);

const binaryDocument = structuredClone(saved);
delete binaryDocument.buffers[0].uri;
binaryDocument.buffers[1].uri = "data:application/octet-stream;base64," + base64.fromByteArray(Uint8Array.from(law.buffers[1]));
const jsonBytes = Buffer.from(JSON.stringify(binaryDocument));
const jsonLength = Math.ceil(jsonBytes.length / 4) * 4;
const binBytes = Buffer.from(law.buffers[0]);
const binLength = Math.ceil(binBytes.length / 4) * 4;
const glb = Buffer.alloc(20 + jsonLength + 8 + binLength);
glb.write("glTF", 0);
glb.writeUInt32LE(2, 4);
glb.writeUInt32LE(glb.length, 8);
glb.writeUInt32LE(jsonLength, 12);
glb.write("JSON", 16);
glb.fill(0x20, 20, 20 + jsonLength);
jsonBytes.copy(glb, 20);
glb.writeUInt32LE(binLength, 20 + jsonLength);
glb.write("BIN\0", 24 + jsonLength);
binBytes.copy(glb, 28 + jsonLength);
const report = await validateBytes(glb, { uri: "export.glb" });
assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues));
const primitive = (await io.readBinary(glb)).getRoot().listMeshes()[0].listPrimitives()[0];
assert.deepEqual([...primitive.getAttribute("POSITION").getArray()], [0, 1, 0]);
assert.deepEqual([...primitive.getAttribute("COLOR_0").getArray()], law.buffers[1]);
assert.deepEqual([...Object.values(resources)].map(bytes => [...bytes]), law.buffers);

const json = structuredClone(saved);
for (const [index, buffer] of json.buffers.entries()) {
  buffer.uri = "data:application/octet-stream;base64," + base64.fromByteArray(Uint8Array.from(law.buffers[index]));
}
const inline = await validateBytes(new TextEncoder().encode(JSON.stringify(json)), { uri: "export.gltf" });
assert.equal(inline.issues.numErrors, 0, JSON.stringify(inline.issues));
assert.deepEqual(law.document, saved);

for (const item of law.images) {
  let valid = false;
  if (item.uri.startsWith("data:") && item.uri.includes(",")) {
    const comma = item.uri.indexOf(",");
    try {
      if (item.uri.slice(0, comma).endsWith(";base64")) atob(item.uri.slice(comma + 1));
      else decodeURIComponent(item.uri.slice(comma + 1));
      valid = true;
    } catch {}
  }
  assert.equal(valid, item.valid, item.uri);
}
console.log("Self-contained output and image URI validity matched independent glTF and Web codecs");
