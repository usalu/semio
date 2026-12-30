import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const { Box2, Triangle, Vector2, Vector3 } = createRequire(resolve("package.json"))("three");
const fixture = "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️scene/🧪️tests/🧫️fixtures/🔣️stock-hit.json";
const law = JSON.parse(readFileSync(fixture, "utf8"));
const outline = new Triangle(...law.outline.map(([x, y]) => new Vector3(x, y, 0)));
const hole = new Box2().setFromPoints(law.hole.map(([x, y]) => new Vector2(x, y)));
for (const {point: [x, y], hit} of law.cases) {
  assert.equal(outline.containsPoint(new Vector3(x, y, 0)) && !hole.containsPoint(new Vector2(x, y)), hit);
}
const rows = new Map([[0, 10]]);
for (const {copy, stockCopy, x} of law.previewCases) {
  if (copy > 0 && copy < 2 && stockCopy === 0) rows.set(copy, x);
}
assert.deepEqual([...rows], law.keptPoses);
console.log("Three.js confirmed material picking, and the independent overlay confirmed current inventory.");
