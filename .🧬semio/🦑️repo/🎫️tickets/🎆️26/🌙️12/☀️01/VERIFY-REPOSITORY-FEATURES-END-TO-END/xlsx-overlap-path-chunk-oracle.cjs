const fs = require("node:fs");
const path = require("node:path");
const _ = require("lodash");
const assert = require("node:assert/strict");
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, "xlsx-overlap-path-chunk-cases.json"), "utf8"));
assert.ok(_.isEqual(_.reverse(_.cloneDeep(fixture.steps)), fixture.expectedPop));
console.log("lodash neutral path LIFO parity passed");
