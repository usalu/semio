const assert = require("node:assert/strict");
const { Graph } = require("graphlib");
const fixture = require("../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/mutation-plan.json");
for (const law of fixture.cases) {
  const layouts = new Graph();
  law.layout.forEach(({id, x, y}) => layouts.setNode(id, {x, y}));
  const forward = [], inverse = [];
  law.old.forEach((id, widget) => {
    forward.push({kind:"create", widget, index:law.widgetStart + widget});
    const old = layouts.node(id);
    if (old) forward.push({kind:"place", widget, x:old.x + fixture.offset, y:old.y + fixture.offset});
  });
  law.wires.forEach((_, wire) => forward.push({kind:"connect", wire, index:law.wireStart + wire}));
  for (let wire = law.wires.length - 1; wire >= 0; wire--) inverse.push({kind:"disconnect", wire});
  for (let widget = law.old.length - 1; widget >= 0; widget--) {
    if (layouts.hasNode(law.old[widget])) {
      const previous = layouts.node(law.new[widget]);
      inverse.push(previous ? {kind:"restorePosition", widget, ...previous} : {kind:"deletePosition", widget});
    }
    inverse.push({kind:"delete", widget});
  }
  assert.deepEqual(forward, law.forward); assert.deepEqual(inverse, law.inverse);
}
console.log("mutation forward/inverse graph oracle passed", fixture.cases.length);
