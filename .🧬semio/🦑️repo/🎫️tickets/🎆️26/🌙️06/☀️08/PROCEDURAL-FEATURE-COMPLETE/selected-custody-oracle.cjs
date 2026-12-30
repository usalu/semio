const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const fixture = require("./selected-custody.json");
for (const law of fixture.cases) {
  const graph = new Graph();
  law.sourceIds.slice(0, law.admitted).forEach((id, index) => graph.setNode(String(index), { id }));
  const owned = graph.nodes().map(index => graph.node(index).id);
  assert.deepEqual(law.cancel ? [] : owned, law.transferred);
  assert.deepEqual(law.cancel ? owned : [], law.retired);
}
console.log("selected custody oracle passed");
