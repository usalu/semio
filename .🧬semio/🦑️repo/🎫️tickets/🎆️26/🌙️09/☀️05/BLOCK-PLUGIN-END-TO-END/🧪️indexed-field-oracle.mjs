import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { Validator } from "jsonschema";
const root = "🧰️framework/🔨️modules/🌱️value/📸️snapshot/👁️read/📋️field-clone/🧪️laws/";
const read = p => JSON.parse(readFileSync(root + p, "utf8"));
const fixture = read("indexed.json");
assert(new Validator().validate(fixture, read("indexed.schema.json")).valid);
for (const test of fixture.cases) if (test.cancelAfter === null && !test.cancelOnCapacity && !test.staleOnCapacity) assert.equal(fixture.rows[test.index] ?? null, test.expected);
console.log("schema and independent optional indexed selection passed");
