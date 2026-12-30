const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const Ajv = require("ajv");
const fixture = require(path.resolve(__dirname, "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/build-phases.json"));
const schema = JSON.parse(fs.readFileSync(path.resolve(__dirname, "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧮️phase-ledger/🧬️schema/🔣️.json"), "utf8"));
const validate = new Ajv({ strict: false }).compile(schema);
assert.ok(validate(fixture.ledger), JSON.stringify(validate.errors));
const { ledger, expected, node } = fixture;
const [project, target] = ledger.task.split(":");
const milliseconds = seconds => Math.round(seconds * 1000);
const reproject = {
  id: [node, "phase", ledger.pid, ledger.atMs].join("-"), node, task: ledger.task, project, target,
  atMs: ledger.atMs, final: ledger.final, durationMs: milliseconds(ledger.totalSeconds),
  otherDurationMs: milliseconds(ledger.otherSeconds), source: "phase-ledger",
  phases: ledger.rows.map(({ phase, seconds, count, bytes, within }) => ({ name: phase, durationMs: milliseconds(seconds), count, bytes, within })),
};
assert.deepEqual(reproject, expected);
assert.equal(reproject.phases.reduce((total, row) => total + (row.within ? 0 : row.durationMs), reproject.otherDurationMs), reproject.durationMs);
console.log("Native build phase fixture matches the declared producer schema and timing projection");
