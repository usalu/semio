import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { sha256 } from "@noble/hashes/sha2.js";

const { pageBytes, sourceLength, cancelAfter } = JSON.parse(readFileSync(process.argv[2], "utf8"));
assert.ok(Number.isInteger(sourceLength) && sourceLength > 0 && sourceLength < pageBytes);
assert.equal(pageBytes, 4096);
assert.deepEqual(cancelAfter, [...new Set(cancelAfter)].sort((left, right) => left - right));

const source = Buffer.from(Array.from({ length: sourceLength }, (_, offset) => offset % 251 + 1));
const expected = new Uint8Array(pageBytes);
expected.set(source);
const reconstructed = Buffer.alloc(pageBytes, 0xff);
const stepBytes = 250;
for (let offset = 0; offset < pageBytes; offset += stepBytes) {
  const end = Math.min(offset + stepBytes, pageBytes);
  const sourceEnd = Math.min(end, sourceLength);
  if (offset < sourceEnd) source.copy(reconstructed, offset, offset, sourceEnd);
  reconstructed.fill(0, Math.max(offset, sourceEnd), end);
}

for (const cut of cancelAfter) {
  assert.ok(Number.isInteger(cut) && cut >= 0 && cut <= Math.ceil(pageBytes / stepBytes));
  const length = Math.min(cut * stepBytes, pageBytes);
  const reference = Buffer.from(sha256(expected.subarray(0, length))).toString("hex");
  assert.equal(createHash("sha256").update(reconstructed.subarray(0, length)).digest("hex"), reference);
}
assert.deepEqual(reconstructed, Buffer.from(expected));
console.log("Fixed-page fixture agrees on each initialized prefix, complete body and zero tail.");
