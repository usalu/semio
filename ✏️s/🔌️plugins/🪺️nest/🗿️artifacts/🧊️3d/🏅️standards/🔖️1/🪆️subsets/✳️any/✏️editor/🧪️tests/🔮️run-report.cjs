const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const _ = require("lodash");
const f = JSON.parse(fs.readFileSync(path.join(__dirname, "🧫️fixtures/🔣️run-report.json"), "utf8"));
assert.equal(String(_.sum([f.bestPlaced, f.bestUnplaced]) - f.live), f.expected["live-unplaced"]);
assert.equal(`${(f.cargo.fill * 100).toFixed(1)} %`, f.expected["cargo:bin #1:fill"]);
assert.equal(`${f.cargo.mass.toFixed(1)} kg`, f.expected["cargo:bin #1:mass"]);
