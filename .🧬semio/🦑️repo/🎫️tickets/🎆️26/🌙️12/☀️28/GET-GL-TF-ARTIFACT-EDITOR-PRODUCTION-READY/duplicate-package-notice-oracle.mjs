import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { posix } from "node:path";
import { unzipSync, zipSync } from "fflate";

const fixture = JSON.parse(await readFile(process.argv[2], "utf8"));
const entries = fixture.files.map(([name, value]) => [name, Buffer.from(value)]);
const files = unzipSync(zipSync(Object.fromEntries(entries)));
const paths = new Set();
const duplicates = [];
for (const name of Object.keys(files)) {
  const clean = posix.normalize(name);
  if (paths.has(clean)) duplicates.push(clean);
  paths.add(clean);
}
assert.deepEqual(duplicates, [fixture.duplicate]);
assert.notDeepEqual(files["assets/shape.bin"], files["assets/./shape.bin"]);
console.log("An independently read ZIP contains both colliding package paths.");
