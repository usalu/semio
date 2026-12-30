import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const db = new Database(":memory:");
const query = db.query(`
  WITH RECURSIVE
  prefix(n) AS (
    VALUES(0) UNION ALL
    SELECT n + 1 FROM prefix
    WHERE n < min(length(?1), length(?2)) AND substr(?1, n + 1, 1) = substr(?2, n + 1, 1)
  ),
  cut(head) AS (SELECT max(n) FROM prefix),
  suffix(n) AS (
    VALUES(0) UNION ALL
    SELECT n + 1 FROM suffix, cut
    WHERE n < min(length(?1), length(?2)) - head AND substr(?1, -n - 1, 1) = substr(?2, -n - 1, 1)
  ),
  bounds AS (SELECT head, max(suffix.n) AS tail FROM suffix, cut)
  SELECT length(CAST(substr(?1, 1, head) AS BLOB)) AS start,
    length(CAST(substr(?1, head + 1, length(?1) - head - tail) AS BLOB)) AS removed,
    substr(?2, head + 1, length(?2) - head - tail) AS inserted
  FROM bounds
`);
const rows = readFileSync("✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/🧬️native/🧬️mutations/📝️replace-document/🧪️tests/replace-range.tsv", "utf8").trimEnd().split("\n").slice(1);
for (const row of rows) {
  const [name, base, next, start, removed, inserted = ""] = row.split("\t");
  assert.deepEqual(query.get(base, next), { start: Number(start), removed: Number(removed), inserted }, name);
}
console.log(`${rows.length} UTF-8 ranges matched the SQLite oracle`);
db.close();
