const { readFileSync } = require("node:fs");
const assert = require("node:assert/strict");
const f = JSON.parse(readFileSync(__dirname + "/xml-radix-membership-cases.json", "utf8"));
const seen = new Set();
const actual = f.keys.map(key => { const result = !seen.has(key); seen.add(key); return result; });
assert.deepEqual(actual, f.inserted);
console.log(`independent Set oracle: ${actual.length} operations passed`);
