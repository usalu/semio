import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { validateBytes } from "gltf-validator";
import { parse } from "jsonc-parser";

const fixture = parse(await readFile(process.argv[2], "utf8"));
for (const row of fixture) {
  const document = { asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: [0] }], nodes: [{ camera: 0 }], cameras: [row.camera] };
  const wire = JSON.stringify(document, null, 2);
  assert.deepEqual(Object.keys(parse(wire).cameras[0]), row.keys, row.name);
  const { issues } = await validateBytes(Buffer.from(wire), { format: "gltf" });
  assert.equal(issues.numErrors, 0, JSON.stringify(issues.messages));
}
console.log("Khronos and independent JSON parsing matched both flattened camera shapes.");
