const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const fixture = require(require("node:path").resolve("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/induced-wires.json"));
for (const law of fixture.cases) {
  const graph = new Graph({ directed: true, multigraph: true });
  law.widgets.forEach(id => graph.setNode(id));
  law.wires.forEach(([from, to, id, fromPort, toPort], index) => graph.setEdge(from, to, { index, id, from, to, fromPort, toPort }, String(index)));
  const selected = new Set(law.selected.map(index => law.widgets[index]));
  const induced = graph.filterNodes(id => selected.has(id));
  const actual = induced.edges().map(edge => induced.edge(edge)).sort((a, b) => a.index - b.index);
  assert.deepEqual(actual.map(edge => edge.index), law.expected);
  assert.deepEqual(actual.map(({ id, from, to, fromPort, toPort }) => [from, to, id, fromPort, toPort]), law.expected.map(index => law.wires[index]));
}
console.log("induced wire graphlib oracle passed");
