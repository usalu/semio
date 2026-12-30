const assert = require("node:assert/strict");
const prefix = "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/";
const fixture = require(prefix + "original-json.json");
for (const law of fixture.cases) {
  const value = JSON.parse(law.source);
  const rows = Array.isArray(value) ? value : value.operations;
  assert.deepEqual(rows.map(row => row.operation), law.operations);
  assert.deepEqual(JSON.parse(JSON.stringify(value)), value);
}
console.log("original graph JSON interoperability passed", fixture.cases.length);
