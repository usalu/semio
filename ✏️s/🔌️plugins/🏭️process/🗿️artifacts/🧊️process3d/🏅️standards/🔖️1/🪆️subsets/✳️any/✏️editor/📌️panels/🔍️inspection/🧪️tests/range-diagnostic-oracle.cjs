const fs = require("node:fs");
const path = require("node:path");
const Ajv = require("ajv");

const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, "range-diagnostic.json"), "utf8"));
const text = { type: "string", minLength: 1 };
const language = { type: "object", additionalProperties: false, required: ["en", "de"], properties: { en: text, de: text } };
const valid = new Ajv({ strict: true }).compile({
  type: "object",
  additionalProperties: false,
  required: ["parameter", "texts", "cases"],
  properties: {
    parameter: { type: "object", additionalProperties: false, required: ["id", "label", "unit", "min", "max", "step"], properties: { id: text, label: language, unit: { enum: ["length"] }, min: { type: "number" }, max: { type: "number" }, step: { type: "number", exclusiveMinimum: 0 } } },
    texts: language,
    cases: {
      type: "array",
      minItems: 4,
      items: {
        type: "object",
        additionalProperties: false,
        required: ["name", "value", "diagnostic"],
        properties: { name: text, value: { type: "number" }, diagnostic: { oneOf: [{ type: "null" }, { type: "object", additionalProperties: false, required: ["operator", "bound", "value"], properties: { operator: { enum: ["≤", "≥"] }, bound: text, value: text } }] } },
      },
    },
  },
});
if (!valid(fixture)) throw new Error(JSON.stringify(valid.errors));

const millimetres = (metres) => String(Number((metres * 1000).toFixed(1)));
const { min, max } = fixture.parameter;
for (const { name, value, diagnostic } of fixture.cases) {
  const expected = value > max ? { operator: "≤", bound: millimetres(max), value: millimetres(value) } : value < min ? { operator: "≥", bound: millimetres(min), value: millimetres(value) } : null;
  if (JSON.stringify(expected) !== JSON.stringify(diagnostic)) throw new Error(`unexpected range diagnostic for ${name}: ${JSON.stringify(expected)}`);
}
console.log(`validated ${fixture.cases.length} range diagnostic cases`);
