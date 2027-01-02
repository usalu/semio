import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const { CurvePath, LineCurve, Vector2 } = createRequire(resolve("package.json"))("three");
const fixture = JSON.parse(readFileSync(new URL("./curve-structure-fixture.json", import.meta.url), "utf8"));
const path = points => {
  const result = new CurvePath();
  for (let i = 1; i < points.length; i++) result.add(new LineCurve(new Vector2(...points[i - 1]), new Vector2(...points[i])));
  return result;
};
for (const points of [fixture.original, fixture.inserted]) {
  const curve = path(points);
  assert.equal(curve.getLength(), fixture.length);
  Object.values(fixture.pins).forEach((distance, index) => {
    const point = curve.getPoint(distance / fixture.length);
    assert.ok(point.distanceTo(new Vector2(...fixture.pinPoints[index])) < 1e-8);
  });
}
console.log("Three.js independently confirms target length and pinned positions before and after midpoint insertion.");
