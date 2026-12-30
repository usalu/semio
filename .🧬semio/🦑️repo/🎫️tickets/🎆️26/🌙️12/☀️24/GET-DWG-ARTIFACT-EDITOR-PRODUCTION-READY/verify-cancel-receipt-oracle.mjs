import assert from "node:assert/strict";
import { Database } from "bun:sqlite";

const fixture = await Bun.file(process.argv[2]).json();
const { active, cases } = fixture.cancelCompletion;
const database = new Database(":memory:");
try {
  const matchesActiveCompletion = database.query(`
    WITH active AS (SELECT json($active) AS source),
    candidate AS (SELECT json_patch(
      json_set(source, '$.pageIndex', -1, '$.result', 'accepted'), json($overrides)
    ) AS source FROM active)
    SELECT count(*) AS matched
    FROM active JOIN candidate
    WHERE candidate.source ->> '$.pageIndex' = -1
      AND candidate.source ->> '$.result' = 'accepted'
      AND NOT EXISTS (
        SELECT key, value FROM json_each(active.source)
        EXCEPT
        SELECT key, value FROM json_each(candidate.source)
      )
  `);
  for (const { name, overrides, completed } of cases) {
    const result = matchesActiveCompletion.get({
      $active: JSON.stringify(active),
      $overrides: JSON.stringify(overrides),
    });
    assert.equal(result.matched, Number(completed), name);
  }
  console.log(`SQLite checked ${cases.length} cancellation completion cases`);
} finally {
  database.close();
}
