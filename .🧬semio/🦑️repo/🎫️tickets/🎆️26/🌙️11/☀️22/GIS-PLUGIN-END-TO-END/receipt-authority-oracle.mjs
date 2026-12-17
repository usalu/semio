import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const path = resolve(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌌️bin-04/🔬️unit/📮️document-codec-replay-and-projection-gate-laws/receipt-authority.json");
const law = JSON.parse(readFileSync(path, "utf8"));
const octet = { type: "integer", minimum: 0, maximum: 255 };
const schema = { type: "object", additionalProperties: false, required: ["sessionByte", "counterByte", "cases"], properties: {
  sessionByte: octet, counterByte: octet,
  cases: { type: "array", minItems: 1, items: { type: "object", additionalProperties: false, required: ["name", "sessionByte", "receiptSessionByte", "counterByte", "generation", "accepted"], properties: {
    name: { type: "string", minLength: 1 }, sessionByte: octet, receiptSessionByte: octet, counterByte: octet,
    generation: { type: "integer", minimum: 0 }, accepted: { type: "boolean" },
  } } },
} };
const valid = new Ajv({ allErrors: true }).compile(schema);
if (!valid(law)) throw new Error(JSON.stringify(valid.errors));
for (const row of law.cases) {
  const accepted = row.sessionByte === law.sessionByte && row.receiptSessionByte === law.sessionByte && row.counterByte === law.counterByte && row.generation === 0;
  if (accepted !== row.accepted) throw new Error(row.name);
}
console.log(`Validated ${law.cases.length} receipt authority outcomes`);
