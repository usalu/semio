const fs = require("node:fs");
const _ = require("lodash");
const fixture = JSON.parse(fs.readFileSync("✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🖇️bind-thumbnail/🧪️tests/🧫️asset-source.json", "utf8"));
for (const row of fixture.cases) {
  const ordinal = _.sortedIndexBy(fixture.assets, {asset: row.asset}, "asset");
  const found = fixture.assets[ordinal]?.asset === row.asset;
  const source = found ? fixture.assets[ordinal].source : null;
  if (ordinal !== row.ordinal || found !== row.found || source !== row.source) throw Error(row.asset);
}
console.log("lodash source lookup: " + fixture.cases.length + " cases passed");
