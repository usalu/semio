const fs = require("node:fs");
const assert = require("node:assert/strict");
const { isEqual } = require("lodash");
const path = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️asset-content-and-patch/🧪️tests/🔎️image-borrow/🔣️.json";
const cases = JSON.parse(fs.readFileSync(path, "utf8")).cases;
for (const row of cases) assert.equal(isEqual(row.owner, "image"), row.available);
console.log(`Raster image borrow fixture: ${cases.length} lodash cases passed`);
