const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { blake3 } = require("@noble/hashes/blake3.js");
const law = JSON.parse(fs.readFileSync(path.join(__dirname, "🧪️range-recipient.json")));
const original = Uint8Array.from({ length: 513 }, (_, i) => (i * 31 + 17) % 251);
const input = original.subarray(1, 512);
let offset = 0, pending = 0;
const parts = [];
for (const row of law.steps) {
  if (row.action === "copy") {
    assert.equal(pending, 0);
    const part = input.subarray(offset, Math.min(offset + law.maximumFragment, input.length));
    parts.push(Buffer.from(part));
    pending = part.length;
  } else if (row.action === "ack") {
    assert.ok(pending > 0);
    offset += pending;
    pending = 0;
  } else throw Error("unknown action");
  const copied = parts.reduce((sum, part) => sum + part.length, 0);
  assert.equal(copied, row.copied);
  assert.equal(pending, row.pending);
  assert.equal(offset, row.offset);
  assert.equal(offset === law.size && pending === 0, row.complete);
}
const output = Buffer.concat(parts);
assert.deepEqual(output, Buffer.from(input));
assert.equal(Buffer.from(blake3(output)).toString("hex"), law.outputHash);
console.log(`noble BLAKE3 range recipient: ${law.steps.length} turns passed`);
