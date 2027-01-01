const fs = require("node:fs"), path = require("node:path"), _ = require("lodash"), Ajv = require("ajv/dist/2020");
const read = name => JSON.parse(fs.readFileSync(path.join(__dirname, "site", name), "utf8"));
const validate = new Ajv().compile(read("raster-projection-cursor.schema.json"));
const fixture = read("raster-projection-cursor.json");
if (!validate(fixture)) throw Error(JSON.stringify(validate.errors));
for (const test of fixture.cases) {
  let state = "active", copied = 0;
  for (const event of test.events) {
    if (state !== "active") continue;
    if (event.kind !== "step" || !_.isEqual(test.identity, event.current)) { state = "retired"; continue; }
    copied = Math.min(4, copied + event.budget);
    if (copied === 4) state = "complete";
  }
  if (!_.isEqual({state, copied}, test.expected)) throw Error(test.name);
}
console.log(fixture.cases.length + " projection cursor cases validated against the lodash oracle");
