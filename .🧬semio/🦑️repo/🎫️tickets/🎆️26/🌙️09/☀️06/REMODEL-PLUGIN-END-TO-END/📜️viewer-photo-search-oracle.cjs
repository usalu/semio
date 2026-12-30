const fs = require("node:fs");
const _ = require("lodash");
const fixture = JSON.parse(fs.readFileSync("✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🖼️photo-search.json", "utf8"));
for (const row of fixture.cases) { const i = _.sortedIndex(fixture.keys, row.key); const found = fixture.keys[i] === row.key ? i : null; if (found !== row.ordinal) throw Error(row.key); }
console.log("lodash viewer photo lookup: " + fixture.cases.length + " cases passed");
