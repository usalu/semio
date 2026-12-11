/** 🧪 Validate the shared Hub blob frames with an independent BLAKE3 implementation. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { blake3 } from "@noble/hashes/blake3.js";

const { cases, pageBytes, modulus } = JSON.parse(await readFile("🌎️hub/🏗️bootstrap/🪞️pair-blobs/🧪️tests/🔣️.json", "utf8"));
for (const row of cases) {
  const bytes = Uint8Array.from({ length: row.length }, (_, offset) => offset % modulus);
  const digest = blake3.create();
  const frames = [];
  for (let offset = 0; offset < bytes.length; offset += pageBytes) {
    const page = bytes.subarray(offset, Math.min(offset + pageBytes, bytes.length));
    frames.push(page.length);
    digest.update(page);
  }
  assert.deepEqual(frames, row.frames);
  assert.equal(Buffer.from(digest.digest()).toString("hex"), row.blake3);
  if (row.corruptOffset !== undefined) {
    bytes[row.corruptOffset] ^= 1;
    assert.notEqual(Buffer.from(blake3(bytes)).toString("hex"), row.blake3);
  }
}
console.log(`${cases.length} bounded Hub frames and BLAKE3 cases matched`);
