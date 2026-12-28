import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { Validator } from "jsonschema";
const read = p => JSON.parse(readFileSync(new URL("./🗑️generated/candidate-" + p, import.meta.url), "utf8"));
const fixture = read("indexed.json");
assert(new Validator().validate(fixture, read("indexed.schema.json")).valid);
assert.equal(fixture.rows[fixture.secondary.index], fixture.secondary.expected);
for (const test of fixture.cases) if (test.cancelAfter === null && !test.cancelOnCapacity && !test.staleOnCapacity) assert.equal(fixture.rows[test.index] ?? null, test.expected);
console.log("indexed secondary fixture validated independently");
