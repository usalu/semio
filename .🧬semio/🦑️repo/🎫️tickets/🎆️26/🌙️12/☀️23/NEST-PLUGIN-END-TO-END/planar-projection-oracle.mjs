import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const require = createRequire(resolve("package.json"));
const { Box2, Matrix3, Vector2 } = require("three");
const fixture = "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️scene/🧪️tests/🧫️fixtures/🔣️shuffled-projection.json";
const { sheets, outline, placements, expectedBounds } = JSON.parse(readFileSync(fixture, "utf8"));
const bounds = placements.flatMap(row => {
    const sheet = sheets.find(item => item.stock === row.stock && item.copy === row.sheet);
    if (!sheet) return [];
    const [x, y, angle] = row.pose;
    const transform = new Matrix3().makeTranslation(x + sheet.offset[0], y + sheet.offset[1])
        .multiply(new Matrix3().makeRotation(angle * Math.PI / 180))
        .multiply(new Matrix3().makeScale(row.mirrored ? -1 : 1, 1));
    const box = new Box2().setFromPoints(outline.map(([x, y]) => new Vector2(x, y).applyMatrix3(transform)));
    return [[...box.min.toArray(), ...box.max.toArray()].map(Math.round)];
});
assert.deepEqual(bounds, expectedBounds);
console.log("Three.js confirmed shuffled sheet identity and projected bounds.");
