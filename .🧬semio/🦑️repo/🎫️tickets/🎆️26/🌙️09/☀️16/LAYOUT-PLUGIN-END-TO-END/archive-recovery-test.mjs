/** 🧪 Neutral recovery state vectors. */
import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { readFileSync } from "node:fs";
import { unchangedArchiveOwner } from "./archive-recovery.mjs";
const { cases } = JSON.parse(readFileSync(new URL("./archive-recovery-cases.json", import.meta.url)));
const db = new DatabaseSync(":memory:");
const compare = db.prepare("SELECT json_extract(?, '$.owner') = json_extract(?, '$.owner') AND json_extract(?, '$.owners') = json_extract(?, '$.owners') AND json_extract(?, '$.pages') = json_extract(?, '$.pages') AND json_extract(?, '$.frames') = json_extract(?, '$.frames') AS equal");
for (const row of cases) {
  const a = JSON.stringify(row.before), b = JSON.stringify(row.after);
  assert.equal(Boolean(compare.get(a, b, a, b, a, b, a, b).equal), row.expected, row.name + " SQLite");
  assert.equal(unchangedArchiveOwner(row.before, row.after), row.expected, row.name);
}
db.close();
const journey = readFileSync(new URL("./browser-journey.mjs", import.meta.url), "utf8");
const wrapper = readFileSync(new URL("./wgpu-published-browser.py", import.meta.url), "utf8");
const branch = journey.slice(journey.indexOf("} else if (archiveOnly) {"), journey.indexOf("} else if (binaryExportOnly) {"));
let at = -1;
for (const part of ["exportArtifactDocument", "archive.bytes.subarray", "await importArchive(truncated)", "wgpu shell os.open-artifact relay failed:", "unchangedArchiveOwner(before, after)", "await importArchive(archive.path)", "importedSvg, recoverySvg", "source accepts another edit after import", "afterSourceEdit, recoverySvg"]) {
  const next = branch.indexOf(part, at + 1);
  assert.ok(next > at, "recovery route: " + part);
  at = next;
}
assert.ok(wrapper.includes('"demo-archive-recovery": ["--archive-recovery-only"]'));
console.log(cases.length + " recovery cases passed");
