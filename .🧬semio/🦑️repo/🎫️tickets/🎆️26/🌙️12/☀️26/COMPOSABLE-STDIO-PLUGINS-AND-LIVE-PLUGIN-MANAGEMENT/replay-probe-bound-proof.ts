import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
const root = new URL("../../../../../../../", import.meta.url);
const read = (path: string) => readFileSync(new URL(path, root), "utf8");
const probe = read("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay/🔏️replay-probe/🦀️.rs");
const spr = read("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🦀️.rs");
const binary = read("🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🦀️.rs");
const ids = read("🧰️framework/🔨️modules/📡️replication/🆔️ids/🦀️.rs");
const fixture = JSON.parse(read("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/🔬️unit/📸️group-envelope-read-canonical-revision-and-remote-ingest-laws/parent-replay-probe.json"));
const bound = "DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES";
assert.equal(probe.split("semio_os_spr::" + bound).length - 1, 2);
assert(!probe.includes("semio_os_spr::ids::EDIT_MAXIMUM_BYTES"));
assert(spr.includes(bound));
assert(binary.includes("pub const " + bound + ": usize = semio_framework_replication_ids::EDIT_MAXIMUM_BYTES;"));
const expression = ids.match(/pub const EDIT_MAXIMUM_BYTES: usize = ([0-9 *]+);/)?.[1];
assert(expression);
const maximum = expression.split("*").map(Number).reduce((a, b) => a * b, 1);
const db = new Database(":memory:");
try {
  const accepts = db.query("SELECT ?1 <= ?2 AS allowed");
  for (const [size, expected] of [[maximum - 1, true], [maximum, true], [maximum + 1, false]] as const) assert.equal(Boolean((accepts.get(size, maximum) as { allowed: number }).allowed), expected);
  assert.deepEqual(fixture.cancelAt, [0, 1, 4, 20]);
  assert.equal(fixture.expected.matched, "ArchiveAuthorityUnavailable");
  assert.equal(fixture.expected.cancelled, "Cancelled");
} finally { db.close(); }
console.log("Replay probe source and fixture checks passed; SQLite boundary cases passed");
