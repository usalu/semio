import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { validateBytes } from "gltf-validator";
const data = await readFile(process.argv[2]);
const result = await validateBytes(data, { maxIssues: 20 });
assert.equal(result.issues.numErrors, 0, JSON.stringify(result.issues));
console.log(`Khronos validator accepted ${data.length} GLB bytes`);
