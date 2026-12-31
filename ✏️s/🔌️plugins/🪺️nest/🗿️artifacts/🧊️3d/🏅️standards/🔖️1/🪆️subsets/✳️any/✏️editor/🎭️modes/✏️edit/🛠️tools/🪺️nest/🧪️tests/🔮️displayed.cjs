const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const _ = require("lodash");
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, "🧫️fixtures/🔣️displayed.json"), "utf8"));
for (const row of fixture.cases) assert.deepEqual(_.map(row.live, value => value), row.expected);
