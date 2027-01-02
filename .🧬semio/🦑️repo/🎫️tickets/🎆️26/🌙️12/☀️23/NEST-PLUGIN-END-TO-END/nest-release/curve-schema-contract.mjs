import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const require = createRequire(resolve("package.json"));
const Ajv = require("ajv");
const Ajv2020 = require("ajv/dist/2020");
const root = "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any";
const read = path => JSON.parse(readFileSync(root + "/" + path, "utf8"));
const fixtures = "🧪️tests/🧫️fixtures/🧬️mutations/📏️change-linear/📏️publication/";
const sample = read(fixtures + "📸️snapshot/⬅️before/🔣️.json");
const event = read(fixtures + "🦠️mutation/🔣️.json");
const schemas = "🧬️schema/";
const draft7 = new Ajv({ strict: false, allErrors: true });
const draft2020 = new Ajv2020({ strict: false, allErrors: true });
const planPath = "💡️inferences/📏️linear/🔣️.json";
const readSchema = path => read(schemas + path);
const accept = (validator, value, label) => assert.ok(validator(value), label + ": " + JSON.stringify(validator.errors));

const plan = readSchema(planPath);
const validators = [["inference", draft2020.compile(plan), x => x]];
for (const [label, path, wrap] of [
  ["snapshot", "📸️snapshot/🔣️.json", input => ({ ...sample, rules: { ...sample.rules, linear: input } })],
  ["guarded mutation", "🧬️mutations/📏️change-linear/🧬️schema/🔣️.json", input => ({ ...event.ChangeLinear, replacement: input })],
  ["mutation union", "🧬️mutations/🔣️.json", input => ({ ChangeLinear: { ...event.ChangeLinear, replacement: input } })],
  ["rule edit", "🧬️mutations/⚙️change-rules/🧬️schema/🔣️.json", null],
  ["diff", "🔺️diff/🔣️.json", null],
]) {
  const schema = readSchema(path);
  validators.push(wrap ? [label, draft7.compile(schema), wrap]
    : [label, draft7.compile({ $ref: "#/definitions/LinearSnapshot", definitions: schema.definitions }), x => x]);
}

const priorities = ["Input", "LongestFirst", "ShortestFirst"];
const { priority, ...missingPriority } = sample.rules.linear;
for (const [label, validate, wrap] of validators) {
  for (const priority of priorities) accept(validate, wrap({ ...missingPriority, priority }), label + " " + priority);
  assert.equal(validate(wrap(missingPriority)), false, label + " missing priority");
  assert.equal(validate(wrap({ ...missingPriority, priority: "Unknown" })), false, label + " unknown priority");
}
console.log("Six Curve schema surfaces agree on all three processing orders and reject missing/invalid values.");
