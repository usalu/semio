const assert = require("node:assert/strict");
const { Graph, alg } = require("graphlib");
const fixture = require("../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/packet-handoff.json");
const graph = new Graph({ directed: true });
fixture.transitions.forEach(({from, to}) => graph.setEdge(from, to));
assert.deepEqual(alg.topsort(graph), ["widgets","ids","wires","packet","packed"]);
for (const law of fixture.cancellations) assert.deepEqual([...law.staged].reverse(), law.restore);
console.log("packet transfer and rollback graph oracle passed", fixture.transitions.length + fixture.cancellations.length);
