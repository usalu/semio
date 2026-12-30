const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const fixture = require("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/✏️host-authoring/🏗️construction-and-registry/serial-genesis.json");
for (const law of fixture.cases) {
  const identities = new Graph();
  law.existing.forEach(id => identities.setNode(id));
  let serial = fixture.baseline;
  let candidate;
  do { candidate = "s" + ++serial; } while (identities.hasNode(candidate));
  assert.equal(candidate, law.expected);
}
console.log("fresh host serial graph oracle passed", fixture.cases.length);
