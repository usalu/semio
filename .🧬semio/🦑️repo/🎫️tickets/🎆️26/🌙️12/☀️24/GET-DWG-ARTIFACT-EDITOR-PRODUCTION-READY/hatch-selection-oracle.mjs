import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { EllipseCurve, LineCurve, ShapeUtils, Vector2 } from "three";

const fixtures = JSON.parse(await readFile(process.argv[2], "utf8"));
for (const fixture of fixtures) {
  const edges = fixture.pieces.map(piece => piece.kind === "arc"
    ? new EllipseCurve(...piece.center, piece.radius, piece.radius, piece.start, piece.start + piece.sweep)
    : new LineCurve(new Vector2(...piece.from), new Vector2(...piece.to)));
  const endpoints = edges.flatMap(edge => [edge.getPoint(0), edge.getPoint(1)]);
  const clusters = [];
  for (const point of endpoints) {
    const group = clusters.find(group => group[0].distanceTo(point) < 1e-8);
    if (group) group.push(point); else clusters.push([point]);
  }
  const closed = clusters.every(group => group.length === 2);
  assert.equal(closed, fixture.loops !== null, fixture.name);
  if (!closed) continue;
  const ring = edges.find(edge => edge instanceof EllipseCurve).getPoints(1024);
  assert.ok(Math.abs(Math.abs(ShapeUtils.area(ring)) - fixture.loops[0].area) < 1e-5, fixture.name);
}
console.log("Three.js verified " + fixtures.length + " selected hatch boundary cases");
