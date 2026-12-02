const fs = require("node:fs");
const path = require("node:path");
const clipping = require("polygon-clipping");
const assert = require("node:assert/strict");
const cases = JSON.parse(fs.readFileSync(path.join(__dirname, "xlsx-rectangle-overlap-cases.json"), "utf8"));
const polygon = ([r1,c1,r2,c2]) => [[[c1,r1],[c2+1,r1],[c2+1,r2+1],[c1,r2+1],[c1,r1]]];
for (const test of cases) {
    const found = test.candidates.some(candidate => clipping.intersection(polygon(test.target), polygon(candidate)).length > 0);
    assert.equal(found, test.overlap);
}
console.log("polygon-clipping neutral rectangle parity passed");
