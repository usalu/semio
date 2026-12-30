const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const prefix = "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/";
const fixture = require(prefix + "typed-completion.json");
for (const law of fixture.states) {
  const custody = new Graph(); custody.setNode(law.phase); if (law.slot) custody.setNode("emission");
  assert.equal(custody.hasNode("ready") && custody.hasNode("emission"),law.complete);
  assert.equal(custody.hasNode("closing") && custody.hasNode("emission"),law.rollback);
}
console.log("typed completion custody graph oracle passed",fixture.states.length);
