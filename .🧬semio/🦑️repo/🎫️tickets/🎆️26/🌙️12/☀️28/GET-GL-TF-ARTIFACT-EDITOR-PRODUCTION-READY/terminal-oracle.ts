import assert from "node:assert/strict";
import Ajv from "ajv";

const fixture = await Bun.file(process.argv[2]!).json();
const ajv = new Ajv();
const owner = fixture[0].receiver;

for (const row of fixture) {
  let actual = "other-owner";
  if (row.receiver === owner) {
    if (row.body === "typed-operation-complete") actual = "succeeded";
    else if (row.body === "") actual = "cancelled";
    else {
      const witness = JSON.parse(row.body);
      const valid = ajv.compile({
        type: "object",
        required: ["version", "kind", "operationId", "generation", "outcome"],
        properties: {
          version: { const: 1 },
          kind: { const: "terminal" },
          operationId: { const: String(row.operation) },
          generation: { const: String(row.generation) },
          outcome: { enum: ["complete", "cancelled", "fault"] },
        },
      });
      actual = valid(witness)
        ? { complete: "succeeded", cancelled: "cancelled", fault: "faulted" }[witness.outcome]!
        : "unconfirmed";
    }
  }
  assert.equal(actual, row.status, `operation ${row.operation}`);
}

console.log(`${fixture.length} terminal result fixtures passed the Ajv oracle.`);
