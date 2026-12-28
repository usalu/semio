import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
const fixture = JSON.parse(await readFile(process.argv[2], "utf8"));
const validate = new Ajv().compile({ type: "string", pattern: "^semio-blob:[0-9a-f]{64}:[1-9][0-9]*b$" });
for (const test of fixture.cases) {
  const roots = [];
  let valid = true;
  for (const url of test.urls) {
    if (!url.startsWith("semio-blob:")) continue;
    if (!validate(url)) { valid = false; break; }
    const [root, extent] = url.slice(11, -1).split(":");
    const bytes = Number(extent);
    if (!Number.isSafeInteger(bytes) || bytes > 2 ** 30) { valid = false; break; }
    roots.push([root, bytes]);
  }
  roots.sort(([a, x], [b, y]) => a.localeCompare(b) || x - y);
  if (roots.some((row, i) => i && row[0] === roots[i-1][0] && row[1] !== roots[i-1][1])) valid = false;
  assert.deepEqual(valid ? roots : null, test.roots, test.name);
}
console.log(`Ajv oracle agreed with ${fixture.cases.length} byte-root cases`);
