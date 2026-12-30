import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const exportRoot = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🚪️io/📤️export");
const fixture = JSON.parse(await readFile(join(exportRoot, "🧪️tests", "🧫️fixtures", "r2004-preamble.json"), "utf8"));
const expected = Buffer.from(fixture.prefixHex, "hex");
assert.equal(expected.length, 128);
assert.equal(expected.readUInt32LE(0x28), 128);
assert.equal(expected.toString("ascii", 0, 6), fixture.version);
assert.equal(expected[0x0b], fixture.maintenanceRelease);
assert.equal(expected[0x0c], fixture.legacyMarker);
assert.deepEqual([...expected.subarray(0x11, 0x13)], fixture.writerVersion);
assert.deepEqual([...expected.subarray(0x16, 0x18)], fixture.applicationVersion);
assert.equal(expected.readUInt16LE(0x13), fixture.codepage);
assert.equal(expected.readUInt32LE(0x0d), fixture.previewAddress);
assert.equal(expected.readUInt32LE(0x20), fixture.summaryAddress);
assert.equal(expected.readUInt32LE(0x2c), fixture.applicationAddress);
assert.equal(expected.readUInt32LE(0x30), fixture.applicationHistoryAddress);
assert.deepEqual([expected.readUInt32LE(0x34), expected.readUInt32LE(0x38)], fixture.applicationTail);

const source = await readFile(join(exportRoot, "🦀️.rs"), "utf8");
const start = source.indexOf("struct R2004Preamble");
const end = source.indexOf("\n// 🚫️async:", start);
assert.ok(start >= 0 && end > start);
const fixtureFields = [
  ["version", "b" + JSON.stringify(fixture.version)],
  ["maintenance_release", fixture.maintenanceRelease],
  ["legacy_marker", fixture.legacyMarker],
  ["writer_version", JSON.stringify(fixture.writerVersion)],
  ["application_version", JSON.stringify(fixture.applicationVersion)],
  ["codepage", fixture.codepage],
  ["preview_address", fixture.previewAddress],
  ["summary_address", fixture.summaryAddress],
  ["application_address", fixture.applicationAddress],
  ["application_history_address", fixture.applicationHistoryAddress],
  ["application_tail", JSON.stringify(fixture.applicationTail)],
];
const harness = source.slice(start, end) +
  "\nfn main() { use std::io::Write; let prefix = R2004Preamble {" +
  fixtureFields.map(([key, value]) => `\n    ${key}: ${value},`).join("") +
  "\n}.encode(); std::io::stdout().write_all(&prefix).unwrap(); }\n";

const generated = join(ticket, "🗑️generated");
await mkdir(generated, { recursive: true });
const scratch = await mkdtemp(join(generated, "preamble-"));
try {
  const executable = join(scratch, process.platform === "win32" ? "wire.exe" : "wire");
  const compile = spawnSync("repo", ["tools", "exec", "--light", "rustc", "--", "--edition=2021", "-", "-o", executable], { input: harness, stdio: ["pipe", "inherit", "inherit"] });
  assert.ifError(compile.error);
  assert.equal(compile.status, 0);
  const run = spawnSync(executable);
  assert.ifError(run.error);
  assert.equal(run.status, 0);
  assert.deepEqual(run.stdout.subarray(0, 128), expected);
  assert.deepEqual(run.stdout.subarray(128), Buffer.alloc(128));
  console.log("The Rust encoder matches the independent AC1018 sample across all 128 public prefix bytes.");
} finally {
  await rm(scratch, { recursive: true, force: true });
}
