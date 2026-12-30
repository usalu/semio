const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const fixture = require("../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/wire-completion.json");
for (const law of fixture.cases) {
  const graph = new Graph();
  for (let i = 0; i < law.actual; i++) graph.setNode(String(i));
  assert.equal(law.ready && law.yielded !== null && graph.nodeCount() === law.yielded, law.complete);
}
console.log("wire completion graph oracle passed", fixture.cases.length);
