import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import Ajv from "ajv";
const root = "✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations";
const fixture = JSON.parse(readFileSync(root + "/🎛️change-object-value/🧪️tests/🔣️.json", "utf8"));
const schema = JSON.parse(readFileSync(root + "/🎛️change-object-value/🧬️schema/🔣️.json", "utf8"));
test("set and reset follow the authored mutation schema", () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  assert.equal(validate(fixture.set), true, JSON.stringify(validate.errors));
  assert.equal(validate(fixture.reset), true, JSON.stringify(validate.errors));
  assert.equal(validate({ ...fixture.set, value: {kind: "text", value: ""} }), false);
});
test("live mutation aggregate owns the authored value change", () => {
  const aggregate = JSON.parse(readFileSync(root + "/🔣️.json", "utf8"));
  assert.ok(aggregate.oneOf.some(row => row.$ref === schema.$id));
  assert.match(readFileSync(root + "/🦀️.rs", "utf8"), /ChangeObjectValue\(ChangeObjectValue\)/u);
});
