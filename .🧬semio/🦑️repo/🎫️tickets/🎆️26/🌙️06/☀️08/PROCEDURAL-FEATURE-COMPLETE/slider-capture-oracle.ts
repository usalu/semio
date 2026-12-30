import { Database } from "bun:sqlite";
import { strict as assert } from "node:assert";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎚️Slider/🧪️tests/🧩️component/release-endpoint.json";
const db = new Database(":memory:");
const changes = db.query(`SELECT json_group_array(value) AS result FROM (SELECT 25 AS value WHERE $terminal != 'thumb-up' UNION ALL SELECT $move WHERE $move IS NOT NULL UNION ALL SELECT $up WHERE $terminal = 'up' AND $move IS NOT NULL AND $up != $move UNION ALL SELECT 10 WHERE $terminal IN ('cancel','lost-cancel','lost') UNION ALL SELECT 40 WHERE $retry = 1)`);
const commits = db.query(`SELECT json_group_array(value) AS result FROM (SELECT $up AS value WHERE $terminal = 'up' UNION ALL SELECT 40 WHERE $retry = 1)`);
for (const row of fixture.cases) {
  const args = { $terminal: row.terminal, $move: row.move, $up: row.up, $retry: "retry" in row && row.retry ? 1 : 0 };
  assert.deepEqual(JSON.parse((changes.get(args) as { result: string }).result), row.changes, row.id);
  assert.deepEqual(JSON.parse((commits.get({ $terminal: args.$terminal, $up: args.$up, $retry: args.$retry }) as { result: string }).result), row.commits, row.id);
}
db.close();
console.log("SQLite verified slider gesture traces:", fixture.cases.length);
