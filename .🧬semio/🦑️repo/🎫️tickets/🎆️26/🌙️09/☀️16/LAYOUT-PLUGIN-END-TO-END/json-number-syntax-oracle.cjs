const assert = require("node:assert/strict");
const fs = require("node:fs");
const cases = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
for (const value of cases.valid) assert.equal(typeof JSON.parse(value), "number", value);
for (const value of cases.invalid) assert.throws(() => JSON.parse(value), SyntaxError, value);
process.stdout.write("number syntax independent oracle passed\n");
