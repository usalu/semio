import { readFile } from "node:fs/promises";
import { DatabaseSync } from "node:sqlite";
import assert from "node:assert/strict";

const fixture = JSON.parse(await readFile(new URL("./door-root-ranked.fixture.json", import.meta.url), "utf8"));
assert.equal(fixture.fanout, 16);
const db = new DatabaseSync(":memory:");
db.exec("CREATE TABLE slots (rank INTEGER PRIMARY KEY, backing TEXT NOT NULL)");
const insert = db.prepare("INSERT INTO slots VALUES (?, ?)");
const evaluate = db.prepare(`
WITH RECURSIVE levels(n) AS (
  SELECT 0 UNION ALL SELECT n + 1 FROM levels WHERE n < :height
), selected AS (
  SELECT rank, backing FROM slots WHERE rank = :rank
)
SELECT
  (SELECT count(*) FROM levels) AS requiredDepth,
  :fanout * :height + 6 AS workQuote,
  EXISTS(SELECT 1 FROM slots GROUP BY backing HAVING count(*) > 1) AS duplicateBacking,
  EXISTS(SELECT 1 FROM selected) AS inRange,
  (SELECT count(*) FROM slots WHERE backing = (SELECT backing FROM selected)) AS selectedAliases,
  (SELECT count(DISTINCT rank + 2) FROM slots WHERE backing = (SELECT backing FROM selected)) AS distinctDiscriminators
`);
for (const test of fixture.cases) {
  db.exec("DELETE FROM slots");
  for (const [rank, backing] of test.rows.entries()) insert.run(rank, backing);
  const actual = evaluate.get({height:test.height, rank:test.rank, fanout:fixture.fanout});
  const inRange = Boolean(actual.inRange);
  const result = {
    requiredDepth:actual.requiredDepth,
    workQuote:actual.workQuote,
    duplicateBacking:Boolean(actual.duplicateBacking),
    strictAddressAdmit:inRange && actual.selectedAliases === 1,
    occurrenceDistinct:inRange && actual.distinctDiscriminators === actual.selectedAliases,
    budgetAdmits:inRange && test.depthGrant >= actual.requiredDepth && test.workGrant >= actual.workQuote
  };
  assert.deepEqual(result, test.expected, test.name);
}
db.close();
console.log(`SQLite checked ${fixture.cases.length} identity and rank-budget cases; occurrence uniqueness is a model, not an ownership proof.`);
