import { strict as assert } from "node:assert";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import law from "./typed-archive-boundary.fixture.json";

const member = { type: "object", required: ["readable", "forward", "inverse", "ordinal", "text"], additionalProperties: false, properties: { readable: { type: "boolean" }, forward: { type: "integer", minimum: 0 }, inverse: { type: "integer", minimum: 0 }, ordinal: { type: ["integer", "null"], minimum: 0 }, text: { type: "string" } } };
const schema = { type: "object", required: ["policy", "cases"], additionalProperties: false, properties: { policy: { type: "object", required: ["maximumCount", "ordinalExclusive"], additionalProperties: false, properties: { maximumCount: { type: "integer", minimum: 0 }, ordinalExclusive: { type: "integer", minimum: 1 } } }, cases: { type: "array", minItems: 1, items: { type: "object", required: ["name", "members", "expected"], additionalProperties: false, properties: { name: { type: "string" }, members: { type: "array", minItems: 1, items: member }, expected: { enum: ["admitted", "limit", "unreadable"] } } } } } };
const validate = new Ajv({ allowUnionTypes: true }).compile(schema);
assert(validate(law), JSON.stringify(validate.errors));
const db = new Database(":memory:");
db.run("create table members(readable integer, forward integer, inverse integer, ordinal integer, text text)");
const insert = db.query("insert into members values (?, ?, ?, ?, ?)");
const query = db.query("select case when min(readable)=0 then \"unreadable\" when max(forward > ? or inverse > ? or coalesce(ordinal >= ?, 0))=1 then \"limit\" else \"admitted\" end as outcome from members");
for (const row of law.cases) {
  db.run("delete from members");
  for (const m of row.members) insert.run(Number(m.readable), m.forward, m.inverse, m.ordinal, m.text);
  const actual = row.members.some(m => !m.readable) ? "unreadable" : row.members.some(m => m.forward > law.policy.maximumCount || m.inverse > law.policy.maximumCount || (m.ordinal !== null && m.ordinal >= law.policy.ordinalExclusive)) ? "limit" : "admitted";
  const independent = query.get(law.policy.maximumCount, law.policy.maximumCount, law.policy.ordinalExclusive) as { outcome: string };
  assert.equal(actual, row.expected, row.name);
  assert.equal(independent.outcome, row.expected, row.name);
}
db.close();
console.log(JSON.stringify({ cases: law.cases.length, oracle: "Ajv and SQLite", typedArchiveDecoder: false, productionPolicy: false }));
