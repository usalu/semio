const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const fixture = require("../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/mapped-wire-build.json");
for (const law of fixture.cases) {
  const identities = new Graph(), mapping = new Graph();
  [...law.existing, ...law.copies].forEach(id => identities.setNode(id));
  law.old.forEach((id, i) => mapping.setNode(id, law.new[i]));
  let serial = fixture.baseline, id;
  do { id = "s" + ++serial; } while (identities.hasNode(id));
  assert.deepEqual({ id, from: mapping.node(law.source.from), to: mapping.node(law.source.to), from_port: law.source.from_port, to_port: law.source.to_port }, law.expected);
}
console.log("mapped wire graph oracle passed", fixture.cases.length);
