import assert from "node:assert/strict";
import { NodeIO } from "@gltf-transform/core";
import { validateBytes } from "gltf-validator";

const cases = await Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🎞️retained-import/👷️file-work/🧪️tests/direct-bin.json").json();
const io = new NodeIO();
const documents = [];
for (const item of cases.filter((entry: { result: string }) => entry.result === "bin")) {
  const bytes = Buffer.from(item.payload.split(",")[1], "base64");
  const validation = await validateBytes(bytes, { format: "glb" });
  assert.equal(validation.issues.numErrors, 0, JSON.stringify(validation.issues.messages));
  assert.equal(validation.issues.messages.some(issue => issue.code === "GLB_UNKNOWN_CHUNK_TYPE"), Boolean(item.omittedOpaqueGlbChunks));
  const parsed = (await io.readBinary(bytes)).getRoot();
  assert.equal(parsed.getAsset().version, "2.0");
  assert.equal(parsed.listBuffers().length, 1);
  documents.push({ name: item.name, declared: parsed.listBuffers().length, omittedOpaqueGlbChunks: Boolean(item.omittedOpaqueGlbChunks) });
}
assert.equal(documents.length, 2);
console.log(JSON.stringify(documents));
