const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const fixture = require("../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/placement.json");
for (const law of fixture.cases) {
  const layouts = new Graph();
  law.layout.forEach(({id, x, y}) => layouts.setNode(id, {x, y}));
  const placements = law.old.map(id => { const at = layouts.node(id); return at ? {x: at.x + fixture.offset, y: at.y + fixture.offset} : null; });
  assert.deepEqual(placements, law.expected);
  const forward = law.old.length + placements.filter(Boolean).length + law.wireCount;
  assert.equal(forward, law.forwardRows); assert.equal(2 * forward, law.totalRows);
}
console.log("placement and undo budget graph oracle passed", fixture.cases.length);
