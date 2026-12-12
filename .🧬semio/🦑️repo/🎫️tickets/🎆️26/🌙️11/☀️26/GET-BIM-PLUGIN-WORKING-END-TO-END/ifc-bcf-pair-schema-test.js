const Ajv2020 = require("ajv/dist/2020");
const fs = require("fs");
const path = require("path");
const root = import.meta.dir;
const schema = JSON.parse(fs.readFileSync(path.join(root, "ifc-bcf-pair-receipt.schema.json"), "utf8"));
const fixture = JSON.parse(fs.readFileSync(path.join(root, "ifc-bcf-pair-receipt-vectors.json"), "utf8"));
const valid = new Ajv2020({ allErrors: true }).compile(schema);
if (!valid(fixture.valid)) throw new Error(JSON.stringify(valid.errors));
for (const test of fixture.invalid) {
  const value = structuredClone(fixture.valid);
  value[test.field] = test.value;
  if (valid(value)) throw new Error(`accepted invalid ${test.field}`);
}
console.log("Ajv paired receipt closed-schema vectors passed");
