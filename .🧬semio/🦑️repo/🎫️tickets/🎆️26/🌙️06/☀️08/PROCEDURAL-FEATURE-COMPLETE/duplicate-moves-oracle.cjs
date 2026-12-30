const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const prefix = "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/";
const fixture = require(prefix + "duplicate-moves.json");
for (const law of fixture.cases) {
  const custody = new Graph(); law.ids.forEach((value,i)=>custody.setNode(String(i), { owner:"source", value }));
  let next = 0;
  for (const funded of law.turns) if (funded && next < law.ids.length) { custody.setNode(String(next), {owner:"output",value:law.ids[next]}); next++; }
  const output = custody.nodes().map(i=>custody.node(i)).filter(node=>node.owner==="output").map(node=>node.value);
  const remaining = custody.nodes().map(i=>custody.node(i)).map(node=>node.owner==="source"?node.value:"");
  assert.deepEqual(output, law.output); assert.deepEqual(remaining, law.remaining);
  assert.equal(next===law.ids.length,law.ready);
}
console.log("duplicate move custody graph oracle passed",fixture.cases.length);
