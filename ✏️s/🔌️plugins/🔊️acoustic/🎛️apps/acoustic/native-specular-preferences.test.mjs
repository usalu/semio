import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { test } from "node:test";
import assert from "node:assert/strict";

const require = createRequire(import.meta.url);
const Ajv = require("ajv");
const { Validator } = require("jsonschema");
const schema = JSON.parse(readFileSync(new URL("./native-specular-preferences.schema.json", import.meta.url), "utf8"));
const fixture = JSON.parse(readFileSync(new URL("./native-specular-preferences.fixture.json", import.meta.url), "utf8"));

test("native window preference examples obey the shared schema", () => {
  const ajv = new Ajv().compile(schema);
  const reference = new Validator();
  for (const [value, valid] of [[fixture.default, true], [fixture.selected, true], ...fixture.invalid.map(value => [value, false])]) {
    assert.equal(ajv(value), valid);
    assert.equal(reference.validate(value, schema).valid, valid);
  }
});

test("per-window envelope preserves the same selection contract", () => {
  const windowSchema = JSON.parse(readFileSync(new URL("./native-specular-window.schema.json", import.meta.url), "utf8"));
  const ajv = new Ajv().addSchema(schema, "https://semio.tech/schema/acoustic/native-specular-preferences").compile(windowSchema);
  const reference = new Validator();
  reference.addSchema(schema, "https://semio.tech/schema/acoustic/native-specular-preferences");
  for (const [value, valid] of [[fixture.default, true], [fixture.selected, true], ...fixture.invalid.map(value => [value, false])]) {
    assert.equal(ajv({ selection: value }), valid);
    assert.equal(reference.validate({ selection: value }, windowSchema).valid, valid);
  }
});
