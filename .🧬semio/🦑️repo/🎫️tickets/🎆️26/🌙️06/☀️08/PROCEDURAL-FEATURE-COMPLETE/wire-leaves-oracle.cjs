const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const fixture = require("../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/wire-leaves.json");
for (const law of fixture.cases) {
  const graph = new Graph();
  law.ids.forEach((id, i) => graph.setNode(String(law.start + i), id));
  const indices = graph.nodes().map(Number).reverse();
  assert.deepEqual(indices, law.reverseIndices);
  assert.deepEqual(indices.map(index => graph.node(String(index))), law.reverseIds);
}
console.log("reverse wire mutation graph oracle passed", fixture.cases.length);
