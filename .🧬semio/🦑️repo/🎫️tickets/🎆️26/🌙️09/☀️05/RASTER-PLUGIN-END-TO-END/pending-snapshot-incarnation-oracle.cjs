const fs = require("node:fs"), path = require("node:path"), _ = require("lodash"), Ajv = require("ajv/dist/2020");
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, "site/pending-snapshot-incarnation.json"), "utf8"));
const validate = new Ajv().compile(JSON.parse(fs.readFileSync(path.join(__dirname, "site/pending-snapshot-incarnation.schema.json"), "utf8")));
if (!validate(fixture)) throw Error(JSON.stringify(validate.errors));
for (const test of fixture.cases) {
  const result = test.leased !== null && _.isEqual(test.snapshot, test.leased) ? test.incarnation : null;
  if (result !== test.result) throw Error(JSON.stringify(test));
}
console.log(fixture.cases.length + " pending lease incarnation cases agree with lodash");
