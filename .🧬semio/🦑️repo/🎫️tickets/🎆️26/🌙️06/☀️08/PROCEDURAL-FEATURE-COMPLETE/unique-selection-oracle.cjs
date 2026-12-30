const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const fixture = require("../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/unique-selection.json");
for (const law of fixture.cases) {
  const identities = new Graph();
  law.old.forEach(id => identities.setNode(id));
  assert.equal(!identities.hasNode(law.candidate), law.unique);
}
console.log("selection uniqueness oracle passed", fixture.cases.length);
