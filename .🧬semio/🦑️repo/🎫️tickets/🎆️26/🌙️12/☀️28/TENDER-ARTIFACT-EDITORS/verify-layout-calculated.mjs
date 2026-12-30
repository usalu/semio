import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";

const fixture = new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/native-layout-calculated.json", import.meta.url);
const cases = JSON.parse(await readFile(fixture, "utf8"));
const db = new Database(":memory:");
const check = db.query(`
  WITH RECURSIVE stories (position) AS (
    SELECT 0 WHERE $storyCount > 0
    UNION ALL SELECT position + 1 FROM stories WHERE position + 1 < $storyCount
  ),
  work AS (
    SELECT position,
      sum(position % 64 = 0) OVER (ORDER BY position) AS checkpoint
    FROM stories
  ),
  outcomes AS (
    SELECT CASE
      WHEN checkpoint = $cancelAt THEN 'cancelled'
      WHEN position = $changeAt THEN 'invalid'
    END AS outcome, position
    FROM work
  )
  SELECT coalesce(
    (SELECT outcome FROM outcomes WHERE outcome IS NOT NULL ORDER BY position LIMIT 1),
    'accepted'
  ) AS outcome
`);
for (const { storyCount, changeAt, cancelAt, result } of cases) {
  assert.equal(check.get({ $storyCount: storyCount, $changeAt: changeAt, $cancelAt: cancelAt }).outcome, result);
}
db.close();
console.log(cases.length + " calculated-field cases passed the SQLite oracle");
