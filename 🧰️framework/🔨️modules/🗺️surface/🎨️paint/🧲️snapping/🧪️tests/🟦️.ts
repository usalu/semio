/** 🧪️ The shared line rules of snapping against the TypeScript twin, the nearest line cross-checked with lodash. */
import { expect, test } from "bun:test";
import minBy from "lodash/minBy";
import { createSnapper, guideCoordinate, type SnapScene } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

type Row = SnapScene & { name: string; zoom: number; point: number[]; expected: number[]; caught: (number | null)[] };

for (const row of fixture.lines as unknown as Row[]) test(`snap lines: ${row.name}`, () => {
  const snapped = createSnapper(row, row.zoom).resolve([row.point[0]!, row.point[1]!]);
  expect({ point: snapped.point, lines: snapped.lines }).toEqual({ point: row.expected as [number, number], lines: row.caught as [number | null, number | null] });
  for (const coordinate of [0, 1] as const) {
    const value = row.point[coordinate]!, canvas = row.canvas;
    const candidates = [
      ...(row.guides ?? []).filter(guide => guideCoordinate(guide.axis) === coordinate).map(guide => guide.position),
      ...(canvas ? (coordinate === 0 ? [canvas.x, canvas.x + canvas.width / 2, canvas.x + canvas.width] : [canvas.y, canvas.y + canvas.height / 2, canvas.y + canvas.height]) : []),
      ...(row.layers ?? []).flatMap(box => coordinate === 0 ? [box.x, box.x + box.width] : [box.y, box.y + box.height]),
      ...(row.grid ? [Math.round(value / row.grid) * row.grid] : []),
    ].filter(line => Math.abs(line - value) <= 8 / row.zoom);
    expect(minBy(candidates, line => Math.abs(line - value)) ?? null).toBe(row.caught[coordinate]!);
  }
});
