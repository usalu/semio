import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { DatabaseSync } from "node:sqlite";

const fixture = await readFile(process.argv[2], "utf8");
const { recordOrder, sortedOrder } = JSON.parse(fixture);
const database = new DatabaseSync(":memory:");
const query = database.prepare(`
  WITH members AS (
    SELECT json_extract(entity.value, '$.handle') AS handle,
           entity.key AS encounter,
           owned.key AS record_order
    FROM json_each(?1, '$.entities') AS entity
    LEFT JOIN json_each(?1, '$.blocks[0].entities') AS owned
      ON owned.value = json_extract(entity.value, '$.handle')
    WHERE COALESCE(json_extract(entity.value, '$.owner'), 1) = 1
  ),
  effective_order AS (
    SELECT json_extract(entry.value, '$[0]') AS handle,
           json_extract(entry.value, '$[1]') AS draw_order,
           row_number() OVER (
             PARTITION BY json_extract(entry.value, '$[0]')
             ORDER BY sort_table.key DESC, entry.key DESC
           ) AS rank
    FROM json_each(?1, '$.sortTables') AS sort_table
    CROSS JOIN json_each(sort_table.value, '$.entries') AS entry
    WHERE json_extract(sort_table.value, '$.block') = 1
  )
  SELECT member.handle
  FROM members AS member
  LEFT JOIN effective_order AS sort ON sort.handle = member.handle AND sort.rank = 1
  ORDER BY CASE WHEN ?2 THEN COALESCE(sort.draw_order, member.handle) END,
           member.record_order IS NULL,
           member.record_order,
           member.encounter
`);
assert.deepEqual(query.all({ 1: fixture, 2: 0 }).map(row => row.handle), recordOrder);
assert.deepEqual(query.all({ 1: fixture, 2: 1 }).map(row => row.handle), sortedOrder);
console.log(JSON.stringify({ recordOrder, sortedOrder }));
