const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const Ajv = require(path.resolve("node_modules/ajv"));
const schemaRoot = "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations";
const read = file => JSON.parse(fs.readFileSync(file, "utf8"));
const schema = read(`${schemaRoot}/🔣️.json`);
const validateMutation = new Ajv({ strict: false }).compile(schema);
const fixtureRoot = `${schemaRoot}/../../🧪️tests/🧫️fixtures/🧬️mutations`;
for (const [kind, icon, variant, field] of [["part", "🧩️", "CreatePart", "part"], ["stock", "🟫️", "CreateStock", "stock"]]) {
  const leaf = `${icon}create-${kind}`;
  const fixture = fs.readdirSync(`${fixtureRoot}/${leaf}`).find(name => name.includes("adds"));
  const authored = read(`${fixtureRoot}/${leaf}/${fixture}/🦠️mutation/🔣️.json`);
  const validate = new Ajv({ strict: false }).compile(read(`${schemaRoot}/${leaf}/🧬️schema/🔣️.json`));
  assert(validateMutation(authored), JSON.stringify(validateMutation.errors));
  assert(validate(authored[variant]), JSON.stringify(validate.errors));
  assert(!validate({ [field]: authored[variant][field], placements: [] }));
  assert(!validate({ ...authored[variant], counterpartSources: ["wrong"] }));
}
for (const [leaf, variant] of [["🗑️delete-part", "DeletePart"], ["🧨️delete-stock", "DeleteStock"]]) {
  const fixture = fs.readdirSync(`${fixtureRoot}/${leaf}`)[0];
  const authored = read(`${fixtureRoot}/${leaf}/${fixture}/🦠️mutation/🔣️.json`);
  const validate = new Ajv({ strict: false }).compile(read(`${schemaRoot}/${leaf}/🧬️schema/🔣️.json`));
  assert(validateMutation(authored), JSON.stringify(validateMutation.errors));
  assert(validate(authored[variant]), JSON.stringify(validate.errors));
  assert(!validate({ ...authored[variant], expectedPlacements: [] }));
}
console.log("PASS atomic 2D kind leaf and aggregate schemas with authored fixtures");
