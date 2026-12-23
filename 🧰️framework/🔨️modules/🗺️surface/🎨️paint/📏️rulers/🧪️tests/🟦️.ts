/** 🧪️ The shared view-aid fixture against the TypeScript twins, with `d3-array` and `d3-scale` as independent oracles. */
import { describe, expect, test } from "bun:test";
import { least, range, tickStep } from "d3-array";
import { scaleLinear } from "d3-scale";
import fixture from "../../🧪️tests/🧫️fixtures/🧲️view-aids/🔣️.json";
import { createSnapper, SNAP_SCREEN_TOLERANCE, type Guide, type GuideAxis, type SnapScene } from "../../🧲️snapping/🟦️.ts";
import { followGuide, gridStep, guideAt, linePositions, releaseGuide, RULER_LABEL_SPACING, rulerMinorCount, rulerStep, type GuideDrag } from "../🟦️.ts";

type SnapRow = SnapScene & { name: string; zoom: number; point: [number, number]; expected: [number, number] };

const oracle = (row: SnapRow, coordinate: 0 | 1): number => {
  const value = row.point[coordinate];
  const axis: GuideAxis = coordinate === 0 ? "vertical" : "horizontal";
  const size = coordinate === 0 ? "width" : "height";
  const origin = coordinate === 0 ? "x" : "y";
  const lines = [
    ...(row.guides ?? []).filter((guide) => guide.axis === axis).map((guide) => guide.position),
    ...(row.canvas ? [row.canvas[origin], row.canvas[origin] + row.canvas[size] / 2, row.canvas[origin] + row.canvas[size]] : []),
    ...(row.layers ?? []).flatMap((layer) => [layer[origin], layer[origin] + layer[size]]),
    ...(row.grid ? [Math.round(value / row.grid) * row.grid] : []),
  ].filter((line) => Math.abs(line - value) <= SNAP_SCREEN_TOLERANCE / row.zoom);
  return least(lines, (line) => Math.abs(line - value)) ?? value;
};

describe("view aids", () => {
  test("snaps", () => {
    for (const row of fixture.snaps as unknown as SnapRow[]) {
      const snapped = createSnapper(row, row.zoom).snap(row.point);
      expect({ name: row.name, snapped }).toEqual({ name: row.name, snapped: row.expected });
      expect(snapped).toEqual([oracle(row, 0), oracle(row, 1)]);
    }
  });

  test("ruler steps and ticks", () => {
    for (const row of fixture.rulers) {
      const step = rulerStep(row.zoom);
      expect(step).toBe(row.step);
      expect(rulerMinorCount(step)).toBe(row.minor);
      expect(tickStep(0, step * 10, 10)).toBe(step);
      expect(scaleLinear([0, step], [0, step * row.zoom])(step)).toBeGreaterThanOrEqual(RULER_LABEL_SPACING);
    }
    for (const row of fixture.lines) {
      expect(linePositions(row.low, row.high, row.step)).toEqual(row.expected);
      expect(range(Math.ceil(row.low / row.step), Math.floor(row.high / row.step) + 1).map((index) => index * row.step + 0)).toEqual(row.expected);
    }
    for (const row of fixture.grid) expect(gridStep(row.spacing, row.zoom)).toBe(row.step);
  });

  test("guide picks and drags", () => {
    for (const row of fixture.picks) expect(guideAt(row.guides as Guide[], row.point as [number, number], row.zoom)).toBe(row.index);
    for (const row of fixture.drags) {
      const start: GuideDrag = { index: row.index, axis: row.axis as GuideAxis, position: 0 };
      const drag = followGuide(start, row.point as [number, number], createSnapper({ grid: (row as { grid?: number }).grid }, 1));
      expect(releaseGuide(drag, row.screen as [number, number], true)).toEqual(row.expected as never);
    }
  });
});
