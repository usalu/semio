import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
const [fixture, production] = process.argv.slice(2);
const rows = await Bun.file(fixture).json();
using db = new Database(":memory:");
const reference = db.query(`
  SELECT CASE WHEN $fuel = 0 THEN 0
    WHEN NOT $prepares THEN 1
    ELSE max(1, min(32, $fuel - 2, $items - 1, $after)) END AS steps
`);
for (const row of rows) {
  const count = reference.get({ $fuel: row.fuel, $prepares: Number(row.prepares), $items: row.items, $after: row.after });
  assert.equal(count?.steps, row.steps, row.id);
}
const source = await Bun.file(production).text();
assert.ok(source.includes("FRAME_PREPARATION_OPPORTUNITIES: usize = 32"));
assert.match(source, /phase_still_prepares[\s\S]*?fuel_remaining\(\) <= 2[\s\S]*?maximum_items <= 1/u);
assert.ok(source.includes("run_frame_owner_turn(cx, opportunities,"));
console.log(`${rows.length} shared preparation share rows agree with SQLite`);
