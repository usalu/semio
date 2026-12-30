import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { blake3 } from "@noble/hashes/blake3.js";

const [fixturePath, cardPath] = process.argv.slice(2);
const fixture = JSON.parse(await readFile(fixturePath, "utf8"));
const source = Uint8Array.from({ length: fixture.length },
  (_, at) => (Math.floor(at / 256) ^ (at * fixture.multiplier + fixture.offset)) & 255);
for (const row of fixture.cases) {
  const bytes = source.slice(0, source.length - (row.truncate ?? 0));
  if (row.flip !== undefined) bytes[row.flip] ^= 128;
  const digest = Buffer.from(blake3(bytes)).toString("hex");
  assert.equal(digest, row.digest, row.id);
  assert.equal(digest === fixture.address, row.accepted, row.id);
  console.log(`${row.id}: ${row.accepted ? "accepted" : "refused"}`);
}
const card = JSON.parse(await readFile(cardPath, "utf8"));
assert.equal(`blake3:${Buffer.from(blake3(Uint8Array.from(card.original))).toString("hex")}`, card.hash);
assert.notEqual(`blake3:${Buffer.from(blake3(Buffer.from(card.otherPreview.split(",")[1], "base64"))).toString("hex")}`, card.hash);
console.log("Mounted card Original and wrong-body witness have distinct independently verified digests.");
