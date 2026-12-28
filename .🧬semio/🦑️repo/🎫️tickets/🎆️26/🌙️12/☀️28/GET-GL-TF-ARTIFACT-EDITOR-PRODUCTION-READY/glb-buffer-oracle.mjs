import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import validator from "gltf-validator";
import { fixtureGlb } from "./glb-fixture.mjs";
const {cases} = JSON.parse(await readFile(process.argv[2], "utf8"));
for (const item of cases) {
  const bytes = fixtureGlb(item.document, item.bin);
  const { issues } = await validator.validateBytes(bytes, { uri: "model.glb", externalResourceFunction: async () => new Uint8Array(4) });
  console.log(item.name, issues.numErrors, issues.messages.map(message=>message.code).join(","));
  const invalid = issues.numErrors > 0 || issues.messages.some(message => message.code === "BUFFER_GLB_CHUNK_TOO_BIG");
  assert.equal(!invalid, item.accept, item.name);
}
console.log("Khronos validator matched all GLB buffer cases");
