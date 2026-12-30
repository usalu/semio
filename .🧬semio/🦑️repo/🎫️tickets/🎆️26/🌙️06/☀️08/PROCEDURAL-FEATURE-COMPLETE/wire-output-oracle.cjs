const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const fixture = require("../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/wire-output.json");
for (const law of fixture.cases) {
  const graph = new Graph({ directed: true, multigraph: true });
  for (const wire of law.wires) graph.setEdge(wire.from, wire.to, wire, wire.id);
  assert.equal(graph.edgeCount(), law.wires.length);
  assert.equal(law.wires.length === law.expected, !law.cancel);
  for (const wire of law.wires) assert.deepEqual(graph.edge(wire.from, wire.to, wire.id), wire);
}
console.log("wire custody graph oracle passed", fixture.cases.length);
