// 🧫️ Writes the byte-tree fixture with a third-party BLAKE3 (@noble/hashes). Run from the repository root.
import { writeFileSync } from "node:fs";
import { blake3 } from "@noble/hashes/blake3.js";
const [out] = process.argv.slice(2);
const CHUNK = 65536, CHILDREN = 2048;
const hex = (b) => Buffer.from(b).toString("hex");
const content = (size, seed) => { const b = Buffer.alloc(size); for (let i = 0; i < size; i += 1) b[i] = (i + seed + Math.floor(i / CHUNK) * 7) % 251; return b; };
const tree = (bytes) => {
  let layer = [];
  for (let at = 0; at < bytes.length; at += CHUNK) layer.push(Buffer.from(blake3(bytes.subarray(at, at + CHUNK))));
  let blobs = layer.length;
  while (layer.length > 1) {
    const above = [];
    for (let at = 0; at < layer.length; at += CHILDREN) above.push(Buffer.from(blake3(Buffer.concat(layer.slice(at, at + CHILDREN)))));
    blobs += above.length;
    layer = above;
  }
  return { root: hex(layer[0]), blobs };
};
const files = [["one byte", 1, 3], ["one full chunk", CHUNK, 5], ["a chunk and a byte", CHUNK + 1, 7], ["three chunks", CHUNK * 3, 11], ["a photo of 2 MB", 2_000_000, 13], ["two node levels", CHUNK * CHILDREN + 1, 17]]
  .map(([name, byteSize, seed]) => ({ name, byteSize, seed, ...tree(content(byteSize, seed)) }));
const a = "0".repeat(64), b = "a".repeat(64);
const lines = [
  { name: "a byte file", references: [{ root: a, byteSize: 5 }], line: `${a}:5b` },
  { name: "images first at one root, ordered by root, repeats dropped", references: [{ root: b, byteSize: 9 }, { root: a, byteSize: 70000 }, { root: a, width: 2, height: 3 }, { root: a, byteSize: 70000 }], line: `${a}:2x3,${a}:70000b,${b}:9b` },
];
const refused = ["", `${a}:0b`, `${a}:05b`, `${a}:1073741825b`, `${a}:5`, `${a}:5b,${a}:5b`, `${b}:5b,${a}:5b`, `${a}:5b,${a}:2x3`, `${a.slice(1)}:5b`, `${"A".repeat(64)}:5b`];
writeFileSync(out, JSON.stringify({ content: "byte i of a file = (i + seed + floor(i / 65536) * 7) mod 251", files, lines, refused }, null, 2) + "\n");
console.log(files.map((f) => `${f.name}: ${f.blobs} blobs`).join("\n"));
