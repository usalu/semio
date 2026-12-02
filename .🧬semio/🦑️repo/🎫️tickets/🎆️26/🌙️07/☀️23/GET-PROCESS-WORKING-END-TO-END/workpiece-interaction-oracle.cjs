const fs = require("fs");
const Ajv = require("ajv");
const fixture = JSON.parse(fs.readFileSync("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/workpiece-interaction.json", "utf8"));
const validate = new Ajv().compile({type:"object", required:["stock","cases"], properties:{stock:{type:"string"},cases:{type:"array",items:{type:"object",required:["utility","selected","hovered","expectedIds","expectedHover","faceDrag","placement"],properties:{utility:{type:"string"},selected:{type:"array",items:{type:"string"}},hovered:{type:"array",items:{type:"string"}},expectedIds:{type:"array",items:{type:"string"}},expectedHover:{type:["string","null"]},faceDrag:{type:"boolean"},placement:{type:"boolean"}}}}}});
if (!validate(fixture)) throw new Error(JSON.stringify(validate.errors));
const escaped = fixture.stock.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
const face = new RegExp(`^${escaped}\\.face\\.(0|[1-9][0-9]*)$`);
const target = id => id === fixture.stock || ((match) => match !== null && BigInt(match[1]) <= 4294967295n)(face.exec(id));
for (const item of fixture.cases) {
  const actual = {ids:item.selected.filter(id => target(id)), hoveredId:item.hovered.find(id => target(id)) ?? null, faceDragActive:item.utility === "select", engagementSessionActive:["cut","drill","attach"].includes(item.utility)};
  const expected = {ids:item.expectedIds, hoveredId:item.expectedHover, faceDragActive:item.faceDrag, engagementSessionActive:item.placement};
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(JSON.stringify({actual,expected}));
}
console.log(`Validated ${fixture.cases.length} independent workpiece projection cases`);
