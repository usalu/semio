import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

const read = (file) => JSON.parse(readFileSync(new URL(file, import.meta.url), "utf8"));
const suite = read("./🧫️natural-export-close.json");
const validate = new Ajv().compile(read("./🧬️natural-export-close.schema.json"));
assert.ok(validate(suite), JSON.stringify(validate.errors));

const missingGeneration = structuredClone(suite);
delete missingGeneration.cases[0].steps[0].handle.generation;
assert.equal(validate(missingGeneration), false);

const unknownEvent = structuredClone(suite);
unknownEvent.cases[0].steps[0].type = "done";
assert.equal(validate(unknownEvent), false);

const database = new Database(":memory:", { strict: true });
try {
  const custody = database.query(`
    WITH RECURSIVE events AS (
      SELECT key AS idx, json_extract(value, '$.type') AS event,
        json_extract(value, '$.handle.app') = json_extract($handle, '$.app')
        AND json_extract(value, '$.handle.document') = json_extract($handle, '$.document')
        AND json_extract(value, '$.handle.revision') = json_extract($handle, '$.revision')
        AND json_extract(value, '$.handle.operation') = json_extract($handle, '$.operation')
        AND json_extract(value, '$.handle.generation') = json_extract($handle, '$.generation') AS owned,
        json_extract(value, '$.capacity') AS capacity,
        json_extract(value, '$.paid') AS paid
      FROM json_each($steps)
    ), trace (n, owner, sourceMoves, retirements, sinkAborts, pagesWritten) AS (
      SELECT 0, $initial, 0, 0, 0, 0
      UNION ALL
      SELECT n + 1,
        CASE WHEN owned AND event = 'cancel' AND capacity AND owner IN ('producer', 'output') THEN 'closing'
             WHEN owned AND event = 'retire' AND paid AND owner = 'closing' THEN 'retired'
             ELSE owner END,
        sourceMoves + CASE WHEN owned AND event = 'cancel' AND capacity AND owner IN ('producer', 'output') THEN 1 ELSE 0 END,
        retirements + CASE WHEN owned AND event = 'retire' AND paid AND owner = 'closing' THEN 1 ELSE 0 END,
        CASE WHEN owned AND event = 'cancel' THEN 1 ELSE sinkAborts END,
        pagesWritten + CASE WHEN owned AND event = 'page' AND owner = 'output' AND sinkAborts = 0 THEN 1 ELSE 0 END
      FROM trace JOIN events ON events.idx = trace.n
    )
    SELECT owner, sourceMoves, retirements, sinkAborts, pagesWritten FROM trace ORDER BY n DESC LIMIT 1
  `);
  for (const { name, initialOwner, steps, expected } of suite.cases) {
    const actual = custody.get({ handle: JSON.stringify(suite.handle), initial: initialOwner, steps: JSON.stringify(steps) });
    assert.deepEqual(actual, expected, name);
  }
  console.log(`Natural export close custody: ${suite.cases.length} independent SQLite traces, 2 rejected AJV shapes`);
} finally {
  database.close();
}
