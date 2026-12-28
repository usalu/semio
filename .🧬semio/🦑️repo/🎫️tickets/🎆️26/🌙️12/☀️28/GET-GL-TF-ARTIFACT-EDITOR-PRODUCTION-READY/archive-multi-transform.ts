import assert from "node:assert/strict";
import { NodeIO } from "@gltf-transform/core";
import { unzipSync } from "fflate";
import { validateBytes } from "gltf-validator";
const root = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/📦️package/🧵️intake/🧭️preflight/🧪️tests/multi.json";
const corpus = await Bun.file(root).json();
for (const row of corpus.cases.filter((entry: any) => !entry.duplicate)) {
const files = unzipSync(Uint8Array.from(row.archive));
const bytes = files["model.gltf"]; const sidecar = files["textures/buffer.bin"];
assert.equal(new TextDecoder().decode(sidecar), row.members[1].content);
const json = JSON.parse(new TextDecoder().decode(bytes));
const validated = await validateBytes(bytes, { format: "gltf", externalResourceFunction: async (uri: string) => { assert.equal(uri, "textures/buffer.bin"); return sidecar; } });
assert.equal(validated.issues.numErrors, 0, JSON.stringify(validated.issues.messages));
const doc = await new NodeIO().readJSON({ json, resources: { "textures/buffer.bin": sidecar } });
assert.equal(doc.getRoot().listBuffers().length, 1);
}
console.log("glTF Transform and Khronos validator accepted the ZIP document and sidecar");
