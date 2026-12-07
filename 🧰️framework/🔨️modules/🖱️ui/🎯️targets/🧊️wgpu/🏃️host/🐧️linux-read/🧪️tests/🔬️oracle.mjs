import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const cases = JSON.parse(readFileSync(new URL("./🔣️.json", import.meta.url), "utf8"));
for (const test of cases) {
  const bytes = Buffer.concat(test.chunks.map((chunk) => Buffer.from(chunk, "hex")));
  let valid = bytes.length <= test.limit;
  try { new TextDecoder("utf-8", { fatal: true }).decode(bytes); } catch { valid = false; }
  assert.equal(valid, test.valid, test.name);
}
assert.equal(cases.length, 6);
console.log(`Validated ${cases.length} neutral cases with Node TextDecoder`);
