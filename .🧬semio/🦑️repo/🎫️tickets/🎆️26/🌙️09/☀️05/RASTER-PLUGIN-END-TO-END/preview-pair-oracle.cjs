const fs = require("node:fs");
const assert = require("node:assert/strict");
const equal = require("lodash/isEqual");
const law = JSON.parse(fs.readFileSync("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️preview/🧪️tests/🔣️.json", "utf8"));
for (const test of law.cases) {
  const sameVersion = equal([test.baseRevision, test.generation, test.revisionByte, test.assetByte], [law.source.baseRevision, law.source.generation, law.source.revisionByte, law.source.assetByte]);
  assert.equal(sameVersion && test.source === "same" && test.grant !== false, test.published, test.id);
}
console.log(`${law.cases.length} independent provenance cases passed`);
