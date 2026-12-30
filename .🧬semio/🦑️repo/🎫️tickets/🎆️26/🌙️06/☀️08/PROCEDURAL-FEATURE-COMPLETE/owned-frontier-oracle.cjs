const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const fixture = require("../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/owned-frontier.json");
for (const law of fixture.cases) {
  const held = new Graph();
  if (!law.sequenceEmpty) held.setNode("sequence");
  if (!law.outputEmpty) held.setNode("output");
  if (!law.fieldsEmpty) held.setNode("fields");
  if (law.pending) held.setNode("pending");
  assert.equal(law.closing && held.nodeCount() === 0, law.finish);
}
console.log("owned cancellation frontier oracle passed", fixture.cases.length);
