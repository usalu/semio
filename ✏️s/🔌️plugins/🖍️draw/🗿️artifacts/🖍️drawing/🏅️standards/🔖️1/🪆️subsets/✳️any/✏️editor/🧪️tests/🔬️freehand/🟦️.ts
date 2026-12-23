/** 🖌️ The shared brush gestures; polygon-clipping independently measures the width of each stroke. */
import { expect, test } from "bun:test";
import polygonClipping from "polygon-clipping";
import fixture from "../🧫️fixtures/🖌️freehand-gestures/🔣️.json";
import { BrushStroke } from "../../../🧬️schema/🧮️geometry/🖌️brush/🟦️.ts";

for (const row of fixture.brush) test(`freehand: ${row.name}`, () => {
  const stroke = new BrushStroke({ size: fixture.size, smoothing: 0, thinning: row.thinning }, 1 / fixture.zoom);
  for (let x = 0; x <= fixture.length; x += fixture.step) stroke.push([x, 0], row.pressure);
  stroke.end([fixture.length, 0]);
  const middle = fixture.length / 2, reach = fixture.size;
  const slice = polygonClipping.intersection([stroke.outline()], [[[middle - 0.01, -reach], [middle + 0.01, -reach], [middle + 0.01, reach], [middle - 0.01, reach]]]);
  const heights = slice.flatMap(polygon => polygon[0]!.map(point => point[1]));
  expect(Math.max(...heights) - Math.min(...heights)).toBeCloseTo(row.width, 6);
});
