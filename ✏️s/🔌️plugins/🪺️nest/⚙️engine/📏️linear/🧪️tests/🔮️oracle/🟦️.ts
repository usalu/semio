#!/usr/bin/env repo
/** 🔮️ Validates the shared linear fixture using Three.js curve and vector operations. */
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { CurvePath, LineCurve, Vector2 } from "three";

const fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/🔣️.json", import.meta.url), "utf8"));
const problem = fixture.problem;
const vector = (point: {x: number; y: number}) => new Vector2(point.x, point.y);
const curve = new CurvePath<Vector2>();
for (let i = 1; i < problem.curve.length; i++) curve.add(new LineCurve(vector(problem.curve[i - 1]), vector(problem.curve[i])));
let cursor = 0;
const placed: unknown[] = [], unplaced: unknown[] = [];
for (const element of problem.elements) {
  const source = new LineCurve(vector(element.start), vector(element.end));
  let start = placed.length ? cursor + problem.gap : 0;
  const identity = {part: element.part, copy: element.copy};
  let offset = 0, index = 0;
  while (index < curve.curves.length) {
    start = Math.max(start, offset);
    if (start + source.getLength() <= offset + curve.curves[index].getLength()) break;
    offset += curve.curves[index++].getLength();
  }
  if (index === curve.curves.length) { unplaced.push(identity); continue; }
  cursor = start + source.getLength();
  const distance = (start + cursor) / 2;
  const point = curve.getPointAt(distance / curve.getLength())!;
  const tangent = curve.curves[index].getTangent(0);
  const sourceTangent = source.getTangent(0);
  const angle = Math.atan2(tangent.y, tangent.x) - Math.atan2(sourceTangent.y, sourceTangent.x);
  placed.push({...identity, distance, center: {x: point.x, y: point.y}, angle});
}
assert.deepEqual(unplaced, fixture.unplaced);
assert.equal(placed.length, fixture.expected.length);
for (let i = 0; i < placed.length; i++) {
  const actual = placed[i] as any, expected = fixture.expected[i];
  assert.equal(actual.part, expected.part); assert.equal(actual.copy, expected.copy);
  for (const [a, b] of [[actual.distance, expected.distance], [actual.center.x, expected.center.x], [actual.center.y, expected.center.y], [actual.angle, expected.angle]]) assert.ok(Math.abs(a - b) < 1e-10);
}
