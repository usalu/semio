import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const values = JSON.parse(readFileSync(new URL("./🔣️dsl-pair.fixture.json", import.meta.url), "utf8"));
const validate = new Ajv().compile({ type: "array", items: { type: "number" }, minItems: 2, maxItems: 2 });
assert(validate(values));
assert.deepEqual(values, [1.25, -2.5]);
assert(!validate([1.25]));
assert(!validate([1.25, -2.5, 0]));
console.log("Ajv independently validates the two-number fixture and arity refusals");
