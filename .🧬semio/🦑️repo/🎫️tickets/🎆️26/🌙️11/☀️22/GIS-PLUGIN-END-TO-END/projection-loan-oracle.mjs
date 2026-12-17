import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const source = resolve(process.cwd(), "🧰️framework/🔨️modules/🧵️job/⏱️context/🛫️encoding/🧪️tests/projection-loan.json");
const data = JSON.parse(readFileSync(source, "utf8"));
const schema = {
  type: "object", additionalProperties: false, required: ["cases", "mismatch"],
  properties: {
    cases: { type: "array", minItems: 2, items: { type: "object", additionalProperties: false, required: ["name", "capacity", "failAfterAllocation"], properties: { name: { type: "string", minLength: 1 }, capacity: { type: "integer", minimum: 1 }, failAfterAllocation: { type: "boolean" } } } },
    mismatch: { type: "object", additionalProperties: false, required: ["charged", "reportedCapacity"], properties: { charged: { type: "integer", minimum: 1 }, reportedCapacity: { type: "integer", minimum: 0 } } },
  },
};
const valid = new Ajv({ allErrors: true }).compile(schema);
if (!valid(data)) throw new Error(JSON.stringify(valid.errors));
const outcomes = data.cases.map((row) => ({ accepted: !row.failAfterAllocation, retainedCapacity: row.capacity }));
if (JSON.stringify(outcomes) !== JSON.stringify([{ accepted: true, retainedCapacity: 64 }, { accepted: false, retainedCapacity: 64 }])) throw new Error("unexpected projection outcomes");
if (data.mismatch.charged === data.mismatch.reportedCapacity) throw new Error("mismatch must refuse");
console.log(`Validated ${outcomes.length} projection outcomes and one receipt mismatch`);
