import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import validator from "gltf-validator";
const {cases} = JSON.parse(await readFile(process.argv[2], "utf8"));
for (const item of cases.filter(item => item.outcome === "ready")) {
  const result = await validator.validateBytes(new Uint8Array(item.glb), {uri: item.name + ".glb"});
  assert.equal(result.issues.numErrors, 0, JSON.stringify(result.issues));
}
console.log("Khronos validator accepted all four GLB fixture variants");
