import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";

const fixture = JSON.parse(readFileSync(process.argv[2], "utf8"));
const db = new DatabaseSync(":memory:");
try {
  const grant = db.prepare(`
    WITH RECURSIVE
      close_grant(depth) AS (VALUES (0) UNION ALL SELECT depth + 1 FROM close_grant WHERE depth < 8),
      close_step(depth) AS (VALUES (1), (1))
    SELECT min(depth) AS depth
    FROM close_grant
    WHERE depth >= (SELECT sum(depth) FROM close_step)
  `).get();
  assert.equal(grant.depth, fixture.closeDepth);
  console.log("SQLite minimum funded close depth =", grant.depth);
} finally {
  db.close();
}
