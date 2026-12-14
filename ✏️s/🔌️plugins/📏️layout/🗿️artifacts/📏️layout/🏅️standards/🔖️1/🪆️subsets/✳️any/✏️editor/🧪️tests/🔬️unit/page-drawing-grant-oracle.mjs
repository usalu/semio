import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const fixture = JSON.parse(readFileSync(new URL("./page-drawing-grant.json", import.meta.url), "utf8"));
const lines = readFileSync(0, "utf8").split(/\r?\n/).filter(line => line.includes("[drawing-grant] "));
const records = lines.map(line => JSON.parse(line.slice(line.indexOf("[drawing-grant] ") + 16)));
assert.equal(records.length, fixture.cases.length);
for (const [index, record] of records.entries()) {
  const expected = fixture.cases[index];
  assert.equal(Buffer.byteLength(expected.pageId, "utf8"), expected.bytes);
  assert.equal(record.pageId, expected.pageId);
  assert.match(record.childId, /^drawing-[A-Za-z0-9-]+$/);
  assert.equal(record.targetId, record.childId);
  for (const key of ["artifactKind", "standard", "subset", "slot"]) assert.equal(record[key], fixture[key]);
}
console.log(JSON.stringify({ cases: records.length, workGrant: fixture.workGrant, ok: true }));
