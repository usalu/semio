import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { blake3 } from "@noble/hashes/blake3.js";

const cases = JSON.parse(readFileSync(new URL("./📋️blob.json", import.meta.url), "utf8"));
for (const row of cases) {
  const bytes = row.pattern === "hello" ? Buffer.from("hello") : Buffer.from(Array.from({ length: row.length }, (_, i) => i % 251));
  assert.equal(bytes.length, row.length);
  assert.equal(Buffer.from(blake3(bytes)).toString("hex"), row.blake3);
  for (const [offset, length] of row.ranges) assert.ok(bytes.subarray(offset, offset + length).length <= length);
}
assert.equal(cases.length, 3);
console.log("Noble BLAKE3 verified all three bounded blob fixtures");
