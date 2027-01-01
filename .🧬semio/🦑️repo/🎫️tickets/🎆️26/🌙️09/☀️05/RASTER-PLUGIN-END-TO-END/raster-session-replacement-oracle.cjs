const fs = require("node:fs"), path = require("node:path"), _ = require("lodash"), Ajv = require("ajv/dist/2020");
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, "site/raster-session-replacement.json"), "utf8"));
const validate = new Ajv().compile(JSON.parse(fs.readFileSync(path.join(__dirname, "site/raster-session-replacement.schema.json"), "utf8")));
if (!validate(fixture)) throw Error(JSON.stringify(validate.errors));
for (const test of fixture.cases) {
  const state = !_.isEqual(fixture.sealed, test.current) && test.grant ? "retiring" : "sealed";
  if (state !== test.state) throw Error(test.name);
}
console.log(fixture.cases.length + " replacement frontier cases agree with lodash");
