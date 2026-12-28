import assert from "node:assert/strict";
import Ajv from "ajv";

const fixtureFile = Bun.argv[2];
if (!fixtureFile) throw new Error("Pass the neutral archive reference fixture");
const fixture = await Bun.file(fixtureFile).json();
const dispatch = fixture.dispatch;
const ajv = new Ajv({ strict: true });
const query = ajv.compile({
  type: "object",
  required: ["part"],
  additionalProperties: false,
  properties: { part: { const: dispatch.capability } },
});
const output = ajv.compile({ type: "integer", minimum: 1, maximum: dispatch.maximumOutput });
for (const row of fixture.query) assert.equal(query(row.value), row.accepted, JSON.stringify(row));
for (const row of dispatch.cases) {
  const work = row.work.reduce((sum: bigint, step: number) => sum + BigInt(step), 0n);
  assert.equal(work <= BigInt(dispatch.maximumWork) && output(row.length), row.accepted, JSON.stringify(row));
}
console.log(`${fixture.query.length + dispatch.cases.length} archive reference cases matched Ajv and BigInt`);
