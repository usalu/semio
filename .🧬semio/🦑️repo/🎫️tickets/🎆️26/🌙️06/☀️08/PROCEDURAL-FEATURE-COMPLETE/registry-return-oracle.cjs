const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const prefix = "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/";
const fixture = require(prefix + "registry-return.json");
for (const law of fixture.cases) {
  const custody = new Graph(); custody.setNode("read");
  if (law.funded && !law.busy) { custody.removeNode("read"); custody.setNode("witness"); }
  assert.equal(custody.hasNode("read"),law.read,law.name);
  assert.equal(custody.hasNode("witness"),law.witness,law.name);
  assert.equal(custody.nodeCount(),1,law.name);
}
console.log("registry return custody graph oracle passed",fixture.cases.length);
