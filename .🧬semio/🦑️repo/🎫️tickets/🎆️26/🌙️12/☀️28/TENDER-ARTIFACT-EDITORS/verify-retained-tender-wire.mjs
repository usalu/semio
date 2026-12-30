import Ajv from "ajv";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const json = path => JSON.parse(readFileSync(path, "utf8"));
const validate = new Ajv({ strict: false }).compile(json("✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/schema.json"));
const outputFile = process.argv[2] ?? new URL("🗑️generated/native-retained-tender-wire-output.json", import.meta.url);
const output = new Map(json(outputFile).map(row => [row.name, row]));
const fixtures = json("✏️s/🔌️plugins/📑️tender/🧪️tests/retained-tender-wire.json");
for (const fixture of fixtures) {
  const { wire, matchesSerdeBytes } = output.get(fixture.name);
  const model = JSON.parse(wire);
  assert.ok(validate(model), JSON.stringify(validate.errors));
  assert.deepEqual(model, fixture.model, fixture.name);
  assert.equal(matchesSerdeBytes, true, fixture.name);
  console.log(fixture.name, "matches exact serde bytes");
}
assert.equal(output.size, fixtures.length);
