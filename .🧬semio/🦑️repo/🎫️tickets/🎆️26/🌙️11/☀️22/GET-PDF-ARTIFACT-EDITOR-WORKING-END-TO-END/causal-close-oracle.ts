import { Database } from "bun:sqlite";
import { deepStrictEqual } from "node:assert";

const db = new Database(":memory:");
try {
  const events = db.query(`
    WITH input(wire) AS (VALUES (x'00')),
    transitions(step, acquired, settled) AS (
      VALUES (0, 0, 0), (1, 1, 0), (2, 0, 1)
    )
    SELECT step,
      sum(acquired - settled) OVER (ORDER BY step) = 0 AS canRetire,
      settled AS receivedCopyItems
    FROM transitions CROSS JOIN input
    WHERE hex(wire) = '00'
    ORDER BY step
  `).all();
  deepStrictEqual(events, [
    { step: 0, canRetire: 1, receivedCopyItems: 0 },
    { step: 1, canRetire: 0, receivedCopyItems: 0 },
    { step: 2, canRetire: 1, receivedCopyItems: 1 },
  ]);
  console.log(JSON.stringify(events));
} finally {
  db.close();
}
