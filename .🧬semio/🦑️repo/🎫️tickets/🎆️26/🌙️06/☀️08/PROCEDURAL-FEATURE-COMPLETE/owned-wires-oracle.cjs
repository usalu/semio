const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const fixture = require("../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/owned-wires.json");
for (const law of fixture.cases) {
  const selected = new Graph();
  law.old.forEach(id => selected.setNode(id));
  const indices = law.wires.flatMap(([from, to], index) => selected.hasNode(from) && selected.hasNode(to) ? [index] : []);
  assert.deepEqual(indices, law.expected);
  const limit = law.cancelAfter ?? indices.length;
  assert.deepEqual(indices.slice(0, limit), law.expected.slice(0, limit));
}
console.log("owned wire order graph oracle passed", fixture.cases.length);
