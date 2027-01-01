const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { blake3 } = require("@noble/hashes/blake3.js");
const rows = JSON.parse(fs.readFileSync(path.join(__dirname, "🧪️vectors.json")));
for (const row of rows) {
  const input = Uint8Array.from({ length: row.size }, (_, i) => (i * 31 + 17) % 251);
  const state = blake3.create();
  for (let at = 0; at < input.length; at += 256) state.update(input.subarray(at, at + 256));
  assert.equal(Buffer.from(state.digest()).toString("hex"), row.hash);
  assert.equal(Buffer.from(blake3(input)).toString("hex"), row.hash);
}
console.log(`noble BLAKE3 incremental verifier: ${rows.length} vectors passed`);
