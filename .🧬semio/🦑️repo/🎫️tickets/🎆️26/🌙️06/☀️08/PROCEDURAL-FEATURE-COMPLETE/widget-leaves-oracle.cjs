const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const prefix = "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/";
const fixture = require(prefix + "widget-leaves.json"), cancel = require(prefix + "widget-cancel.json");
for (const law of fixture.cases) {
  const layouts = new Graph(); law.layout.forEach(({id, x, y}) => layouts.setNode(id, {x, y}));
  const leaves = [];
  for (let widget = law.old.length - 1; widget >= 0; widget--) {
    const at = layouts.node(law.old[widget]);
    if (at) leaves.push({kind:"move", widget, x:at.x + fixture.offset, y:at.y + fixture.offset});
    leaves.push({kind:"create", widget, index:law.start + widget});
  }
  assert.deepEqual(leaves, law.reverse);
}
for (const law of cancel.cases) {
  const held = new Graph();
  if (law.text) held.setNode("text");
  if (law.pending) held.setNode("pending");
  if (law.retirement && !law.retirementEmpty) held.setNode("retirement");
  assert.equal(law.closing && !law.text && law.pending && !law.retirement, law.start);
  assert.equal(law.closing && held.nodeCount() === 0, law.finish);
}
console.log("widget leaves and cancellation graph oracle passed", fixture.cases.length + cancel.cases.length);
