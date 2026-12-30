const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const prefix = "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/";
const fixture = require(prefix + "selection-cursor.json");
for (const law of fixture.cases) {
  const graph = new Graph();
  law.widgets.forEach((id, index) => graph.setNode(String(index), id));
  const indices = [];
  let refused = law.selection.length === 0;
  for (const id of law.selection) {
    if (refused) break;
    const matches = graph.nodes().filter(index => graph.node(index) === id);
    if (!id || matches.length !== 1) { refused = true; break; }
    indices.push(Number(matches[0]));
  }
  assert.equal(refused, law.refused);
  assert.deepEqual(indices, law.indices);
}
console.log("selection ordering graph oracle passed", fixture.cases.length);
