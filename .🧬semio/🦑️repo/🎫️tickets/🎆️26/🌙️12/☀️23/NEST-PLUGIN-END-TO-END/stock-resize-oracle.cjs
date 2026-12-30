const fs = require("fs");
const pc = require("polygon-clipping");
const fixture = JSON.parse(fs.readFileSync("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/stock-resize.json"));
const width = fixture.width + fixture.delta[0], height = fixture.height + fixture.delta[1];
const points = pc.union([[[0, 0], [width, 0], [width, height], [0, height], [0, 0]]])[0][0];
const bounds = [Math.max(...points.map(point => point[0])), Math.max(...points.map(point => point[1]))];
if (JSON.stringify(bounds) !== JSON.stringify(fixture.expected)) throw Error("Stock resize fixture mismatch");
console.log("polygon-clipping stock resize fixture passed");
