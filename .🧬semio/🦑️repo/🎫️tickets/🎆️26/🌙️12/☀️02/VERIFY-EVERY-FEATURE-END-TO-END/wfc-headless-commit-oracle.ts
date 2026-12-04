import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import fixture from "../../../../../../../✏️s/🔌️plugins/🀄️wfc/⚙️engine/💼️job/🧪️tests/🧫️fixtures/🏁️headless-commit/🔣️.json";

using database = new Database(":memory:");
const solutions = database.query<{ assignment: string }, {
  $nodes: number;
  $pins: string;
}>(`
  WITH RECURSIVE colors(pattern) AS (VALUES (0), (1)),
  runs(depth, previous, assignment) AS (
    VALUES (0, -1, json('[]'))
    UNION ALL
    SELECT depth + 1, pattern, json_insert(assignment, '$[#]', pattern)
    FROM runs CROSS JOIN colors
    WHERE depth < $nodes AND previous <> pattern
      AND NOT EXISTS (
        SELECT 1 FROM json_each($pins) AS pin
        WHERE json_extract(pin.value, '$[0]') = depth
          AND json_extract(pin.value, '$[1]') <> pattern
      )
  )
  SELECT assignment FROM runs WHERE depth = $nodes
`);
for (const test of fixture.cases) {
  const rows = solutions.all({ $nodes: fixture.nodes, $pins: JSON.stringify(test.pins) });
  assert.deepEqual(rows.map(row => JSON.parse(row.assignment)), test.assignment === null ? [] : [test.assignment]);
  console.log(JSON.stringify({ pins: test.pins, assignment: test.assignment }));
}
