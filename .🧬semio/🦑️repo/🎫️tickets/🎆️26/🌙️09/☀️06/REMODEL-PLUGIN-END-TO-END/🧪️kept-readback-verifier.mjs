/** 🧪️ Checks the retained browser verifier against neutral cases and SQLite containment. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { Database } from "bun:sqlite";

const [verifier, fixture] = process.argv.slice(2);
const { documentLoadedWholeV1 } = await import(pathToFileURL(verifier).href);
const { members, saved, cases } = JSON.parse(await readFile(fixture, "utf8"));
const db = new Database(":memory:");
const covered = db.query(`
  WITH identity AS (
    SELECT key, json_extract(value, '$.reference.artifact_id', '$.reference.artifact_kind',
      '$.reference.standard', '$.reference.subset', '$.owner.parent.artifact_id',
      '$.owner.parent.artifact_kind', '$.owner.parent.standard', '$.owner.parent.subset',
      '$.owner.slot', '$.owner.child_id') AS identity
    FROM json_each(?1)
  )
  SELECT NOT EXISTS (
    SELECT identity FROM identity WHERE key IN (SELECT value FROM json_each(?2))
    EXCEPT
    SELECT identity FROM identity WHERE key IN (SELECT value FROM json_each(?3))
  ) AS complete
`);
const resolve = indices => ({ members: indices.map(index => members[index]) });
for (const row of cases) {
  const expected = row.held !== null && covered.get(JSON.stringify(members), JSON.stringify(saved), JSON.stringify(row.held)).complete === 1;
  assert.equal(expected, row.complete, `${row.id}: SQLite`);
  assert.equal(documentLoadedWholeV1(resolve(saved), row.held === null ? null : resolve(row.held)), expected, row.id);
}
db.close();
console.log(`${cases.length} retained readback cases matched SQLite`);
