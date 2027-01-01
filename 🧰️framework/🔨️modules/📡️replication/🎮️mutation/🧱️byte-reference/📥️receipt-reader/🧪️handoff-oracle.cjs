const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { blake3 } = require("@noble/hashes/blake3.js");
const law = JSON.parse(fs.readFileSync(path.join(__dirname, "🧪️handoff.json")));
const blob = Uint8Array.from({ length: law.size }, (_, i) => (i * 31 + 17) % 251);
const verified = Buffer.from(blake3(blob));
const published = Buffer.from(blob.subarray(law.from, law.to));
assert.equal(Buffer.from(blake3(published)).toString("hex"), law.outputHash);
let cursor = 0, staged = false;
for (const row of law.events) {
  switch (row.action) {
    case "deny_prepare": assert.equal(staged, false); break;
    case "prepare": assert.equal(staged, false); assert.equal(verified.length, 32); staged = true; break;
    case "cancel": assert.equal(staged, true); staged = false; break;
    case "deny_commit": case "foreign_commit": assert.equal(staged, true); break;
    case "commit": assert.equal(staged, true); cursor++; staged = false; break;
    default: throw Error("unknown event");
  }
  assert.equal(cursor, row.cursor);
  assert.equal(staged, row.staged);
}
assert.equal(cursor, 1);
console.log(`noble BLAKE3 verified handoff: ${law.events.length} events passed`);
