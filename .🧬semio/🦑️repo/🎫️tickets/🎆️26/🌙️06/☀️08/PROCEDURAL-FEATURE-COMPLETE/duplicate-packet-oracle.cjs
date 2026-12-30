const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const fixture = require("../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/duplicate-packet.json");
for (const law of fixture.cases) {
  const graph = new Graph({ directed: true, multigraph: true });
  law.widgets.forEach((id, i) => graph.setNode(id, { old: law.old[i], position: i }));
  for (const wire of law.wires) graph.setEdge(wire.from, wire.to, wire, wire.id);
  assert.equal(law.widgets.length, law.old.length);
  assert.deepEqual(graph.nodes().map(id => graph.node(id).old), law.old);
  assert.equal(graph.edgeCount(), law.wires.length);
  for (const wire of law.wires) assert.deepEqual(graph.edge(wire.from, wire.to, wire.id), wire);
}
assert.notEqual(fixture.refusal.widgetCount, fixture.refusal.oldCount);
console.log("duplicate packet graph oracle passed", fixture.cases.length, "and refusal");
