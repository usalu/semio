const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const fixture = require("../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/mutation-output.json");
for (const law of fixture.cases) {
  const graph = new Graph();
  law.reverse.forEach((id, i) => graph.setNode(String(i), id));
  const values = graph.nodes().map(index => graph.node(index));
  const swaps = law.cancelAfter ?? Math.floor(values.length / 2);
  for (let i = 0; i < swaps; i++) [values[i], values[values.length - i - 1]] = [values[values.length - i - 1], values[i]];
  assert.deepEqual(values, law.expected);
}
console.log("mutation output order graph oracle passed", fixture.cases.length);
