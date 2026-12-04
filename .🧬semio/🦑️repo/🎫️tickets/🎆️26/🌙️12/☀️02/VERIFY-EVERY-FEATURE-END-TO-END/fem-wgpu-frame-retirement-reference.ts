import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";

const fixture = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏃️app-runtime/🧪️tests/🔣️.csv", import.meta.url);
const rows = (await readFile(fixture, "utf8")).trim().split(/\r?\n/u).slice(1);
const db = new Database(":memory:");
try {
  const settle = db.query(`
    WITH RECURSIVE retirement(pages, packets, released, items) AS (
      SELECT ?1, ?2, 0, 0
      UNION ALL SELECT pages, packets - 1, released, items + 2
      FROM retirement WHERE packets > 0
      UNION ALL SELECT pages - 1, 0, released + 1, items + 1
      FROM retirement WHERE packets = 0 AND pages > 0
    )
    SELECT released, items + 1 AS items FROM retirement WHERE pages = 0 AND packets = 0
  `);
  for (const row of rows) {
    const [pages, packets, released, items] = row.split(",").map(Number);
    assert.deepEqual(settle.get(pages, packets), { released, items });
  }
  console.log(`${rows.length} frame-retirement cases match the SQLite reference`);
} finally {
  db.close();
}
