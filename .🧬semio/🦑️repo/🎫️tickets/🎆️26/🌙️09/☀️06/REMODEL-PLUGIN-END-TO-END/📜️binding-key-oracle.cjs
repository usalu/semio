const fs = require("node:fs");
const _ = require("lodash");
const fixture = JSON.parse(fs.readFileSync("✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🖇️bind-thumbnail/🧪️tests/🧫️binding-key.json", "utf8"));
for (const row of fixture.cases) {
  const expected = _.join([String(Buffer.byteLength(row.source)), ":", row.source, fixture.recipe], "");
  if ((expected === row.key) !== row.valid) throw Error(row.key);
}
console.log("lodash canonical key: " + fixture.cases.length + " cases passed");
