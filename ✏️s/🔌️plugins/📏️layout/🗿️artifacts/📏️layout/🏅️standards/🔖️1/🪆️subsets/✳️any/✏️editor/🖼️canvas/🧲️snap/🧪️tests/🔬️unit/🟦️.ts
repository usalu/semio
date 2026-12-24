/** 🧲️ The snap fixture's edge and centre deltas re-decided with `d3-array`'s nearest search over every candidate line. */
import { test, expect } from "bun:test";
import { bisector, range } from "d3-array";
import cases from "../🧫️fixtures/🔣️.json";

const { page } = cases;
const frames = cases.frames.filter((frame) => !cases.exclude.includes(frame.id) && !("visible" in frame && frame.visible === false));
const inner = page.width - page.margins.left - page.margins.right;
const column = (inner - page.columns.gutter * (page.columns.count - 1)) / page.columns.count;
const thirds = (at: number, size: number) => [at, at + size / 2, at + size];
const xs = [
  ...thirds(0, page.width),
  ...thirds(page.margins.left, inner),
  ...range(page.columns.count).flatMap((index) => [page.margins.left + index * (column + page.columns.gutter), page.margins.left + index * (column + page.columns.gutter) + column]),
  ...frames.flatMap((frame) => thirds(frame.x, frame.w)),
].sort((a, b) => a - b);
const ys = [
  ...thirds(0, page.height),
  ...thirds(page.margins.top, page.height - page.margins.top - page.margins.bottom),
  ...page.guides.filter((guide) => guide.h === 0).map((guide) => guide.y),
  ...range(page.baseline.offset, page.height, page.baseline.grid),
  ...frames.flatMap((frame) => thirds(frame.y, frame.h)),
].sort((a, b) => a - b);

function nearest(lines: number[], anchors: number[], tolerance: number): number | null {
  const center = bisector((line: number) => line).center;
  const best = anchors.map((anchor) => lines[center(lines, anchor)]! - anchor).sort((a, b) => Math.abs(a) - Math.abs(b))[0]!;
  return Math.abs(best) <= tolerance ? best : null;
}

for (const row of cases.cases.filter((row) => !("spacing" in row)))
  test(`snapping: ${row.name}`, () => {
    const [x, y, width, height] = row.box as [number, number, number, number];
    const found = [nearest(xs, thirds(x, width), 6 / row.zoom), nearest(ys, thirds(y, height), 6 / row.zoom)];
    row.delta.forEach((expected, axis) => (expected === null ? expect(found[axis]).toBeNull() : expect(found[axis]).toBeCloseTo(expected, 9)));
  });
