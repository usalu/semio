const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { blake3 } = require("@noble/hashes/blake3.js");
const events = JSON.parse(fs.readFileSync(path.join(__dirname, "🧫️fixtures/range-walker.json")));
const size = 65537, start = 65535, end = size;
const content = Buffer.from(Array.from({ length: size }, (_, at) => (at + 23 + Math.floor(at / 65536) * 7) % 251));
const chunks = [content.subarray(0, 65536), content.subarray(65536)];
const hashes = chunks.map(chunk => Buffer.from(blake3(chunk)));
const root = Buffer.concat(hashes);
const steps = [
  { data: root, hash: Buffer.from(blake3(root)), output: Buffer.alloc(0) },
  ...chunks.map((data, i) => ({ data, hash: hashes[i], output: data.subarray(i === 0 ? start : 0, i === 0 ? 65536 : end - 65536) })),
];
let cursor = 0;
const output = [];
for (const event of events) {
  assert.equal(cursor, event.before);
  const step = steps[cursor];
  const supplied = Buffer.from(step.data);
  if (event.action === "corrupt") supplied[0] ^= 1;
  const valid = Buffer.from(blake3(supplied)).equals(step.hash);
  assert.equal(valid, event.action !== "corrupt");
  if (valid) assert.equal(step.output.length, event.output);
  if (event.action === "commit") { output.push(step.output); cursor++; }
  assert.equal(cursor, event.after);
}
assert.equal(cursor, steps.length);
assert.deepEqual(Buffer.concat(output), content.subarray(start, end));
console.log(`noble BLAKE3 staged traversal: ${events.length} events passed`);
