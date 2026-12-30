import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";

const { steps } = JSON.parse(readFileSync(process.argv[2], "utf8"));
const db = new DatabaseSync(":memory:");
const evaluate = db.prepare(`WITH RECURSIVE
  actions(n, action) AS (SELECT CAST(key AS INTEGER), value FROM json_each(?)),
  timeline(n, stopped, prepared) AS (
    SELECT -1, 0, 0 UNION ALL
    SELECT actions.n,
      CASE action WHEN 'cancel' THEN 1 WHEN 'resume' THEN 0 ELSE stopped END,
      prepared OR (action = 'paint' AND NOT stopped)
    FROM actions JOIN timeline ON actions.n = timeline.n + 1
  ) SELECT stopped, prepared FROM timeline WHERE n >= 0 ORDER BY n`);
assert.deepEqual(
  evaluate.all(JSON.stringify(steps.map(step => step.action))).map(({ stopped, prepared }) => [Boolean(stopped), Boolean(prepared)]),
  steps.map(({ stopped, prepared }) => [stopped, prepared]),
);
console.log("Five independent cancellation transitions passed");
