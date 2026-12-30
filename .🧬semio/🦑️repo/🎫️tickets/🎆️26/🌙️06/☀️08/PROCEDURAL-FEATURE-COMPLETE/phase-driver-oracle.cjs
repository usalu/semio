const assert = require("node:assert/strict");
const { Graph, alg } = require("graphlib");
const prefix = "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/";
const fixture = require(prefix + "phase-driver.json");
const graph = new Graph(); fixture.order.forEach(name => graph.setNode(name));
for (let i=0;i+1<fixture.order.length;i++) graph.setEdge(fixture.order[i],fixture.order[i+1]);
assert.deepEqual(alg.topsort(graph),fixture.order);
for(const law of fixture.gates) assert.equal(!law.closing && law.phase===law.expected,law.allowed);
for(const law of fixture.transitions) {
  const next=law.funded && law.result==="success" ? graph.successors(law.phase)[0] : law.phase;
  assert.equal(next,law.after);
}
for(const law of fixture.closures) assert.equal(!law.capture&&!law.wire&&!law.emission,law.empty);
console.log("duplicate phase and cancellation graph oracle passed",fixture.gates.length+fixture.transitions.length+fixture.closures.length);
