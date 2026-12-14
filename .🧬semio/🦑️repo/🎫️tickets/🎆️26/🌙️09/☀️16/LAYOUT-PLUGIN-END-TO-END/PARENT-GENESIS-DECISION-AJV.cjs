const fs = require("fs");
const Ajv = require("ajv");
const path = require("path");
const root = __dirname;
const schema = JSON.parse(fs.readFileSync(path.join(root, "PARENT-GENESIS-DECISION-PROPOSAL-SCHEMA.json")));
const fixture = JSON.parse(fs.readFileSync(path.join(root, "PARENT-GENESIS-DECISION-PROPOSAL-CASES.json")));
const validate = new Ajv({allErrors:true}).compile(schema);
for (const test of fixture.shape) {
  const value = structuredClone(fixture.base);
  if (test.change === "extra") value.child.untrusted = true;
  if (test.change === "missingTransaction") delete value.parent.transaction;
  if (test.change === "badPack") value.child.pack = "%%%";
  if (test.change === "wrongSchema") value.schema = "other";
  if (validate(value) !== test.valid) throw Error(test.id + ": " + JSON.stringify(validate.errors));
}
console.log("Ajv: " + fixture.shape.length + " proposal shape cases passed");
