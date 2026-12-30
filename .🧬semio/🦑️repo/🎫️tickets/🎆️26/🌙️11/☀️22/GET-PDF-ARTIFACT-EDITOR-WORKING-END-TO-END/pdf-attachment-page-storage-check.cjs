const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const { createHash } = require("node:crypto");
const cases = JSON.parse(fs.readFileSync(path.join(__dirname, "pdf-attachment-page-storage-cases.json"), "utf8"));
const generated = path.join(__dirname, "🗑️generated");
fs.mkdirSync(generated, { recursive: true });
const result = spawnSync(process.argv[2], [path.join(__dirname, "pdf-attachment-page-storage-oracle.py"), generated], { encoding: "utf8" });
if (result.status !== 0) throw Error(result.error?.message ?? result.stderr);
const observations = JSON.parse(result.stdout);
assert.equal(observations.length, cases.length);
for (const [index, actual] of observations.entries()) {
  const { bytes, cancelled } = cases[index];
  const body = Buffer.alloc(bytes);
  for (let offset = 0; offset < body.length; offset++) body[offset] = (offset * 31 + 17) & 255;
  const pages = [];
  for (let offset = 0; offset < body.length; offset += 4096) pages.push(body.subarray(offset, offset + 4096).length);
  assert.deepEqual(actual, {
    bytes, cancelled, pageLengths: cancelled ? [] : pages,
    visibleUses: cancelled ? 0 : 2,
    sha256: cancelled ? null : createHash("sha256").update(body).digest("hex")
  });
}
console.log("SQLite page storage and independent Node Buffer oracles passed", cases.length, "cases");
