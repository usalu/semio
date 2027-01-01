const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { blake3 } = require("@noble/hashes/blake3.js");
const law = JSON.parse(fs.readFileSync(path.join(__dirname, "🧪️range-collector.json")));
const bytes = Uint8Array.from({ length: law.size }, (_, i) => (i * 31 + 17) % 251);
const expected = bytes.subarray(law.from, law.to);
assert.equal(Buffer.from(blake3(expected)).toString("hex"), law.outputHash);
let copied = 0, committed = false;
for (const row of law.steps) {
  if (copied < expected.length) copied += Math.min(256, expected.length - copied);
  else committed = true;
  assert.equal(copied, row.copied);
  assert.equal(committed, row.ready);
}
assert.equal(copied, expected.length);
assert.equal(committed, true);
const cross = law.cross;
const crossed = Uint8Array.from({ length: cross.size }, (_, i) => i + 1 === cross.size ? cross.right : cross.left);
assert.equal(Buffer.from(blake3(crossed.subarray(cross.from, cross.to))).toString("hex"), cross.outputHash);
console.log(`noble BLAKE3 range collector: ${law.steps.length} turns passed`);
