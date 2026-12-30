const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const fixture = require("../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/candidate.json");
for (const law of fixture.cases) {
  const identities = new Graph();
  for (const id of [...law.original, ...law.copies]) identities.setNode(id);
  const stem = law.source.replace(/_[0-9]+$/, "");
  let candidate = law.source;
  for (let suffix = 2; identities.hasNode(candidate); suffix++) candidate = stem + "_" + suffix;
  assert.equal(candidate, law.expected);
}
console.log("candidate graph oracle passed", fixture.cases.length);

const frontier = require("../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/candidate-frontier.json");
for (const law of frontier.cases) {
  const graph = new Graph({ directed: true });
  const state = law.closing ? "closing" : law.candidate ? "held" : law.pending ? "pending" : law.retarget ? "retarget" : "empty";
  graph.setEdge("pending", "start"); graph.setEdge("pending", "push"); graph.setEdge("retarget", "retarget");
  assert.equal(graph.hasEdge(state, law.action), law.allowed);
}
console.log("candidate frontier graph oracle passed", frontier.cases.length);
