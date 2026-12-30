const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const fixture = require("../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/wire-remap.json");
for (const law of fixture.cases) {
  const identities = new Graph();
  law.old.forEach((id, index) => identities.setNode(id, { index, mapped: law.new[index] }));
  const from = identities.node(law.from), to = identities.node(law.to);
  assert.deepEqual(from && to ? [from.index, to.index] : null, law.expected);
}
console.log("wire endpoint oracle passed", fixture.cases.length);
