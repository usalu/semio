const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const temp = path.join(__dirname, "🗑️generated");
fs.mkdirSync(temp, { recursive: true });
const code = fs.readFileSync(path.join(__dirname, "pdf-sqlite-blob-finish-fixture.rs"), "utf8")
  .replace("__METHOD__", () => fs.readFileSync(path.join(__dirname, "pdf-sqlite-blob-finish-method.rs"), "utf8"));
const file = path.join(temp, "pdf-sqlite-blob-finish.rs");
const binary = path.join(temp, "pdf-sqlite-blob-finish");
fs.writeFileSync(file, code);
function invoke(command, args) {
  const result = spawnSync(command, args, { encoding: "utf8" });
  if (result.status !== 0) throw Error(result.error?.message ?? result.stderr);
  return result.stdout.trim();
}
invoke("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2021", "--crate-name", "pdf_sqlite_blob_finish", "-Awarnings", file, "-o", binary]);
const cases = JSON.parse(fs.readFileSync(path.join(__dirname, "pdf-sqlite-blob-finish-cases.json"), "utf8"));
const results = invoke(binary, cases.flat().map(String)).split("\n").map(line => line.split(" "));
assert.equal(results.length, cases.length);
for (const [index, result] of results.entries()) {
  const [size, fragment, cap, cancel, breaks, , occupied] = cases[index];
  const [status, copied, sum, max, checkpoints] = [result[0], ...result.slice(1).map(Number)];
  if (cap < size || occupied) {
    assert.deepEqual([status, copied, sum, max, checkpoints], ["invariant", occupied, occupied * 17, 0, 0]);
    continue;
  }
  const span = Math.min(fragment || 4096, 65536);
  const ahead = Math.min(size, breaks);
  const cancelled = cancel <= ahead;
  const length = cancelled ? Math.min(ahead, Math.ceil(cancel / span) * span) : ahead;
  const state = cancelled ? "cancel" : breaks < size ? "invariant" : "complete";
  const values = Buffer.alloc(length);
  for (let offset = 0; offset < length; offset++) values[offset] = (offset * 31 + 17) & 255;
  const expected = [state, length, values.reduce((total, byte) => total + byte, 0), Math.min(span, length), 1 + Math.ceil(length / span)];
  assert.deepEqual([status, copied, sum, max, checkpoints], expected, JSON.stringify({case:cases[index], result}));
}
console.log("Paged BLOB copy and independent Node Buffer reference passed", cases.length, "cases");
