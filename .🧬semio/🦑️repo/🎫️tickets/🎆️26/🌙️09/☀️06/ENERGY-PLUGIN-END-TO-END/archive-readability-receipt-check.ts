import { strict as assert } from "node:assert";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "./archive-readability-receipt.schema.json";
import cases from "./archive-readability-receipt.fixture.json";

const validate = new Ajv().compile(schema);
const db = new Database(":memory:");
const query = db.query("select (? = 'admitted' and ? = ? and ? = ? and ? = ?) as writable");
for (const row of cases) {
  assert(validate(row.receipt), row.name);
  const receipt = row.receipt;
  const result = query.get(receipt.outcome, receipt.policy, row.expectedPolicy, receipt.byteLength, row.expectedLength, receipt.sha256, row.expectedSha256) as { writable: number };
  assert.equal(Boolean(result.writable), row.writable, row.name);
}
assert(!validate({ ...cases[0]!.receipt, outcome: "unreadable" }));
assert(!validate({ ...cases[0]!.receipt, reason: "unexpected" }));
db.close(); console.log(JSON.stringify({ cases: cases.length, oracle: "Ajv and SQLite", productionContract: false }));
