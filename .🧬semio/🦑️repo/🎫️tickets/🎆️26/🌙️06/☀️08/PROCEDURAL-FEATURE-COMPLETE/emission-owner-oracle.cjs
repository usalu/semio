const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const prefix = "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/";
const fixture = require(prefix + "emission-owner.json");
for (const law of fixture.cases) {
  const custody = new Graph();
  if (law.present) custody.setNode("emission");
  if (law.staged) custody.setNode("leaves");
  if (law.present && law.staged) custody.setEdge("emission", "leaves");
  const ready = custody.hasEdge("emission", "leaves");
  assert.equal(!law.closing && law.outputEmpty && ready, law.deliverBeforeRevision);
  assert.equal(law.closing && law.staged, law.rollback);
  for (const current of [false, true]) assert.equal(!law.closing && law.outputEmpty && ready && current, law.deliverBeforeRevision && current);
}
console.log("emission custody graph oracle passed", fixture.cases.length);
