const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const fixture = require(require("node:path").resolve("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/wire-identity.json"));
for (const law of fixture.cases) {
  const graph = new Graph();
  for (const id of [...law.original, ...law.copies]) graph.setNode(id);
  assert.equal(!graph.hasNode(law.candidate), law.free);
}
console.log("wire identity graphlib oracle passed");
