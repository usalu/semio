import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { strict as assert } from "node:assert";

const { Validator } = createRequire(import.meta.url)("jsonschema");
const read = path => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const vectors = read("./rope-admission.json");
const schema = read("../🧬️schema/🔣️.json");
const wire = read("../../../🧪️tests/🔬️unit/🔌️in-port-and-lane-verbs/🧫️fixtures/🧩️block5d-catalog.json");
const validator = new Validator();
for (const test of vectors.cases) {
  wire.grips[1].defaultRopeKind = test.reference;
  assert.equal(validator.validate(wire, schema).valid, [...test.reference].length <= 512);
  const ropes = test.ropes.filter(row => row.id === test.reference);
  const fasteners = ropes.length === 1 ? test.fasteners.filter(row => row.id === ropes[0].defaultFastenerKind) : [];
  const accepted = test.reference === "" || ([...test.reference].length <= 512 && ropes.length === 1 && (!ropes[0].defaultFastenerKind || fasteners.length === 1));
  assert.equal(accepted, test.accepted);
}
console.log("Rope admission vectors and Block wire schema passed");
