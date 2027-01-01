const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { blake3 } = require("@noble/hashes/blake3.js");

const law = JSON.parse(fs.readFileSync(path.join(__dirname, "🧪️range-read-driver.json")));
const digest = bytes => Buffer.from(blake3(bytes));
const hex = bytes => bytes.toString("hex");
const page = Buffer.from(Uint8Array.from({ length: law.chunkBytes }, (_, i) => (i * 31 + 17) % 251));
const leaf = digest(page);
const top = Buffer.concat([leaf, leaf]);
const root = hex(digest(top));
const stored = new Map([[root, top], [hex(leaf), page]]);
const opened = [];
function open(hash) {
  const blob = stored.get(hash);
  assert.equal(hex(digest(blob)), hash);
  opened.push(hash);
  return blob;
}

const tree = open(root);
const parts = [];
for (let index = 0; index < tree.length / 32; index++) {
  const base = index * law.chunkBytes;
  const from = Math.max(law.from - base, 0);
  const to = Math.min(law.to - base, law.chunkBytes);
  if (from >= to) continue;
  const link = hex(tree.subarray(index * 32, (index + 1) * 32));
  const child = open(link);
  parts.push(child.subarray(from, to));
}
const actual = Buffer.concat(parts);
assert.deepEqual(opened, law.opened);
assert.equal(hex(digest(actual)), law.outputHash);
assert.deepEqual(actual, Buffer.concat([page, page]).subarray(law.from, law.to));
console.log("noble BLAKE3 physical range: one root, two equal child occurrences, " + actual.length + " exact bytes");
