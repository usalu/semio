const assert = require("node:assert/strict");
const fs = require("node:fs");
const Ajv = require("ajv");
const schema = JSON.parse(fs.readFileSync(require("node:path").join(__dirname, "fem-2d-recovery.schema.json"), "utf8"));
const validate = new Ajv({allErrors:true}).compile(schema);
if (process.argv[2] === "--self-test") {
  const sample = Object.fromEntries(Object.entries(schema.properties).map(([key, value]) => [key, value.const]));
  assert.equal(validate(sample), true);
  assert.equal(validate({...sample, actions: sample.actions.slice(1)}), false);
  assert.equal(validate({...sample, afterRoster: sample.afterRoster.slice(1)}), false);
  console.log("fixture and negative controls passed");
} else {
  const actual = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
  assert.ok(validate(actual), JSON.stringify(validate.errors));
  console.log("support roster and sequential recovery actions match fixture");
}
