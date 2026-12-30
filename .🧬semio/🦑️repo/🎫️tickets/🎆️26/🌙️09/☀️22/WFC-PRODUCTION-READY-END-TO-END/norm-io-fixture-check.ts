import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
const root = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/🏅️standards/🔖️1/🪆️subsets/✳️any";
const schema = JSON.parse(readFileSync(root + "/🧬️schema/📸️snapshot/🔣️.json", "utf8"));
const fixture = JSON.parse(readFileSync(root + "/🧪️tests/🧫️fixtures/🎪️showcase/🔣️.json", "utf8"));
const validate = new Ajv({ strict: false }).compile(schema);
assert.ok(validate(fixture), JSON.stringify(validate.errors));
console.log("EN1990 showcase validates against its authored schema");
