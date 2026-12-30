const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const prefix = "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/";
const fixture = require(prefix + "capture-owner.json");
for (const law of fixture.transitions) {
  const custody = new Graph(); custody.setNode("donor");
  if (law.funded && law.current) { custody.removeNode("donor"); custody.setNode(law.outcome==="success"?"sequence":"refused"); }
  assert.equal(custody.hasNode("donor"),law.donor,law.name);
  assert.equal(custody.hasNode("sequence"),law.sequence,law.name);
  assert.equal(custody.hasNode("refused"),law.refused,law.name);
  assert.equal(custody.nodeCount(),1,law.name);
}
for (const law of fixture.cases) {
  const count = Number(law.selection)+Number(law.sequence)+Number(law.refused);
  assert.equal(count===0,law.empty);
}
for (const law of fixture.accepted) {
  const receipt = new Graph(); receipt.setNode(String(law.selection), law.widget); receipt.setNode("admitted", law.admitted); receipt.setNode("last", law.last);
  assert.equal(receipt.node("admitted") === law.selection+1 && receipt.node("last") === receipt.node(String(law.selection)), law.accepted);
}
console.log("captured read custody graph oracle passed",fixture.transitions.length+fixture.cases.length);
