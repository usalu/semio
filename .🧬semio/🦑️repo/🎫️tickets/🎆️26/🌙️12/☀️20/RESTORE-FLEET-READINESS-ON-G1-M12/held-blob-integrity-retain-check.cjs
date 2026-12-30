const assert = require("node:assert/strict");
const {createHash} = require("node:crypto");
const {lstatSync, readFileSync} = require("node:fs");
const {homedir} = require("node:os");
const {join} = require("node:path");

const hash = value => createHash("sha256").update(value).digest("hex");
const receipt = join(homedir(), ".local/share/semio/replica-recovery/held-queue-8997-verified-content.json");
const mode = lstatSync(receipt);
assert(mode.isFile() && (mode.mode & 0o077) === 0);
const raw = readFileSync(receipt);
const attestation = JSON.parse(raw);
const input = readFileSync(join(__dirname, "🗑️generated", "queue-custody-0937", "puts.json"));
assert.equal(hash(input), attestation.queueInventorySha256);
const entries = Object.entries(JSON.parse(input));
const expected = new Map(entries.map(([digest, row]) => [digest, row.bytes]));
assert.equal(expected.size, 40397);
assert.equal(attestation.entries.length, expected.size);
let size = 0;
for (const [digest, bytes] of attestation.entries) {
 assert.equal(expected.get(digest), bytes);
 expected.delete(digest);
 size += bytes;
}
assert.equal(expected.size, 0);
assert.equal(size, 3404569398);
assert.equal(attestation.batches.length, 79);
assert.equal(attestation.batches.reduce((count, batch) => count + batch.rows, 0), entries.length);
console.log(JSON.stringify({files:entries.length, bytes:size, receiptSha256:hash(raw)}));
