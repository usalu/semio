/** 🧪️ Prospective capture witness decisions, without a production wire assumption. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const schema = JSON.parse(readFileSync(new URL("./🧫️archive-capture-receipt.schema.json", import.meta.url)));
const fixture = JSON.parse(readFileSync(new URL("./🧫️archive-capture-receipt.json", import.meta.url)));
const validate = new Ajv({ allErrors: true }).compile(schema);
assert.ok(validate(fixture), JSON.stringify(validate.errors));
function decide(input) {
  if (!input.available) return { state: "unavailable" };
  if (input.cancelled) return { state: "cancelled" };
  if (["revision", "generation", "children", "incarnation"].some(key => input.before[key] !== input.after[key])) return { state: "stale" };
  if (input.archiveBytes + input.receiptBytes + input.otherFrameBytes > input.frameLimit) return { state: "over-budget" };
  if (input.instance !== input.recipientInstance || input.operation !== input.recipientOperation) return { state: "foreign" };
  return { state: "received", frontier: input.before };
}
for (const row of fixture.cases) {
  const input = { ...fixture.base, ...row.change }, outcome = decide(input);
  assert.equal(outcome.state, row.expected, row.name);
  assert.deepEqual(outcome.frontier, row.expected === "received" ? input.before : undefined, row.name);
  assert.equal("durable" in outcome, false, row.name);
}
console.log(`schema and ${fixture.cases.length} proposed capture receipt decisions passed`);
