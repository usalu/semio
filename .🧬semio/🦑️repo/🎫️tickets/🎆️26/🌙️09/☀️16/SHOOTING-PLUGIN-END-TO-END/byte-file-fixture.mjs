// Computes the neutral file-reference transfer fixture with @noble/hashes only (the third-party oracle).
import { writeFileSync } from "node:fs";
import { blake3 } from "@noble/hashes/blake3.js";

const hex = (bytes) => Buffer.from(bytes).toString("hex");
const file = (byteSize, seed) => Uint8Array.from({ length: byteSize }, (_, at) => ((at + seed + Math.floor(at / 65536) * 7) % 251) ^ (at % 65536 === 0 ? Math.floor(at / 65536 / 251) : 0));
function tree(bytes) {
  const chunks = [];
  for (let at = 0; at < bytes.length; at += 65536) chunks.push(blake3(bytes.subarray(at, at + 65536)));
  if (chunks.length === 1) return { root: hex(chunks[0]), blobs: 1 };
  if (chunks.length > 2048) throw new Error("one node level only");
  return { root: hex(blake3(Buffer.concat(chunks))), blobs: chunks.length + 1 };
}
const files = [["one byte", 1, 3], ["a chunk and a byte", 65537, 7], ["above the inline sync limit", 193513, 19], ["a model of 40 MB", 40000000, 23]].map(([name, byteSize, seed]) => {
  const { root, blobs } = tree(file(byteSize, seed));
  return { name, byteSize, seed, root, blobs, line: `${root}:${byteSize}b` };
});
const target = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🫧️blob-transfer/🧪️tests/🧫️fixtures/🧱️byte-files/🔣️.json", import.meta.url);
writeFileSync(target, JSON.stringify({ content: "byte i of a file = (i + seed + floor(i / 65536) * 7) mod 251, its first byte of chunk c XOR floor(c / 251) so that every chunk differs", files }, null, 2) + "\n");
