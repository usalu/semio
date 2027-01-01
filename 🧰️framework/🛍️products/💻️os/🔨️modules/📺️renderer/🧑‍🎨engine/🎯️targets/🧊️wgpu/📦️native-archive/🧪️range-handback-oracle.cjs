const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { blake3 } = require("@noble/hashes/blake3.js");
const dir = __dirname;
const law = JSON.parse(fs.readFileSync(path.join(dir, "🧪️range-handback.json")));
const input = JSON.parse(fs.readFileSync(path.join(dir, "🧪️range-collector.json")));
const original = Uint8Array.from({ length: input.size }, (_, i) => (i * 31 + 17) % 251);
const bytes = original.subarray(input.from, input.to);
assert.equal(bytes.length, law.size);
let offset = 0, staged = null;
const received = [];
for (const event of law.events) {
  switch (event.action) {
    case "deny_prepare": assert.equal(staged, null); break;
    case "prepare": assert.equal(staged, null); staged = bytes.subarray(offset, Math.min(offset + law.maximumFragment, bytes.length)); break;
    case "cancel": assert.notEqual(staged, null); staged = null; break;
    case "deny_commit": case "foreign_commit": assert.notEqual(staged, null); break;
    case "commit": assert.notEqual(staged, null); received.push(Buffer.from(staged)); offset += staged.length; staged = null; break;
    default: throw Error("unknown action");
  }
  assert.equal(offset, event.offset);
}
assert.deepEqual(Buffer.concat(received), Buffer.from(bytes));
assert.equal(Buffer.from(blake3(Buffer.concat(received))).toString("hex"), input.outputHash);
console.log(`noble BLAKE3 range handback: ${law.events.length} events passed`);
