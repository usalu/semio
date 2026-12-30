const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const _ = require("lodash");
const cases = JSON.parse(fs.readFileSync(path.join(__dirname, "exact-givens-dec29.json"), "utf8"));
for (const c of cases) assert.equal(_.isEqual(c.left, c.right), c.equal);
console.log(`lodash oracle: ${cases.length} cases passed`);
