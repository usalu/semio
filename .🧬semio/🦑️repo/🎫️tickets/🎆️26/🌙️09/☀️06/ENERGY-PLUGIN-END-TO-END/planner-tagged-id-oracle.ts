import Ajv from "ajv";
import keyBy from "lodash/keyBy";
import { strict as assert } from "node:assert";
const schema = await Bun.file(new URL("planner-tagged-id.schema.json", import.meta.url)).json();
const fixture = await Bun.file(new URL("planner-tagged-id.fixture.json", import.meta.url)).json();
const validate = new Ajv().compile(schema);
assert.ok(validate(fixture), JSON.stringify(validate.errors));
for (const test of fixture.cases) {
  const table = keyBy(test.bindings, (entry: { ordinal: number }) => String(entry.ordinal));
  const values = test.references.map((ref: { kind: string; value: number }) => ref.kind === "existing" ? ref.value : table[String(ref.value)]?.id ?? null);
  assert.deepEqual(values, test.expected, test.name);
}
console.log(`AJV and lodash independently validated ${fixture.cases.length} high-ID resolution cases`);
