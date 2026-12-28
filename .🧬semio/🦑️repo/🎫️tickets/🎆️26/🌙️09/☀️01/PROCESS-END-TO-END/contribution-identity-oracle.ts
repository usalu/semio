import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";

const db = new Database(":memory:");
const input = JSON.parse(readFileSync(process.argv[2]!, "utf8")).scopedPacks;
const cuts = db.query(`
  WITH receivers AS (
    SELECT CAST(items.key AS INTEGER) AS indexId,
           json_extract(items.value, '$.appId') AS app,
           (SELECT json_group_array(topic) FROM (
             SELECT DISTINCT value AS topic FROM json_each(items.value, '$.consumedTopics') ORDER BY value
           )) AS topics
    FROM json_each(?) AS items
  ),
  transitions AS (
    SELECT indexId, topics, lag(topics) OVER (PARTITION BY app ORDER BY indexId) AS previous
    FROM receivers
  )
  SELECT indexId FROM transitions WHERE previous IS NULL OR topics <> previous ORDER BY indexId
`).all(JSON.stringify(input.input)) as { indexId: number }[];
assert.deepEqual(cuts.map(({ indexId }) => indexId), input.cutIndices);
const generations = db.query(`
  SELECT value FROM (SELECT value, lag(value) OVER (ORDER BY CAST(key AS INTEGER)) AS previous FROM json_each(?))
  WHERE previous IS NULL OR value <> previous
`).all(JSON.stringify(input.generationOrder)) as { value: string }[];
assert.deepEqual(generations.map(({ value }) => value), input.generationOrder);
console.log("Scoped contribution identity and generation cut fixtures verified with SQLite");
