import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
const read = (name: string) => JSON.parse(readFileSync(new URL(name, import.meta.url), "utf8"));
const fixture = read("./preview-pending-cases.json");
const validate = new Ajv().compile(read("./preview-pending-schema.json"));
assert(validate(fixture), JSON.stringify(validate.errors));
const db = new Database(":memory:");
const oracle = db.query(`SELECT coalesce(
  json_extract(?1, '$.instance') = json_extract(?2, '$.instance') AND
  json_extract(?1, '$.generation') = json_extract(?2, '$.generation') AND
  json_extract(?1, '$.revision') = json_extract(?2, '$.revision') AND
  json_extract(?1, '$.peer') = json_extract(?2, '$.peer') AND
  json_extract(?1, '$.scene') = json_extract(?2, '$.scene'), 0)
  AND ?3 AND NOT ?4 AND NOT ?5 AND NOT ?6 AND NOT ?7 AS pending`);
for (const row of fixture.cases) {
  const result = oracle.get(JSON.stringify(row.current), JSON.stringify(row.target), +row.working, +row.painted, +row.cancelled, +row.halted, +row.fault) as { pending: number };
  assert.equal(Boolean(result.pending), row.pending, row.id);
}
db.close();
console.log(`${fixture.cases.length} fixture cases matched the SQLite oracle`);
