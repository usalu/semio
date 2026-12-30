const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const prefix = "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/";
const fixture = require(prefix + "selection-owner.json");
for (const law of fixture.cases) {
  const custody = new Graph();
  if (law.source) custody.setNode("source");
  if (law.row) custody.setNode("row");
  if (law.pending) custody.setNode("pending");
  assert.equal(custody.hasNode("source") && !custody.hasNode("row"),law.receive);
  assert.equal(custody.hasNode("source") && custody.hasNode("row") && !custody.hasNode("pending"),law.resolve);
  assert.equal(custody.hasNode("source") && custody.hasNode("row") && custody.hasNode("pending"),law.capture);
}
console.log("selection owner lifecycle graph oracle passed",fixture.cases.length);
