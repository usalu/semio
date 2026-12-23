/** 🧲️ Snapping shares its cases with Rust; d3-array independently finds the nearest candidate over 10,000 boxes. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { least, ascending } from "d3-array";
import { appendSnapIndex, extendSnapIndex, snap, snapIndex, type SnapIndex } from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import cases from "../../../../../🧪️tests/🧫️fixtures/🧮️geometry/🧲️snapping/🔣️.json";

const validate = new Ajv({ strict: false }).compile(schema);
for (const row of cases) test(`snapping: ${row.name}`, () => {
  const { name: _, delta, guides, ...request } = row;
  expect(validate(request)).toBe(true);
  const chunked: SnapIndex = { runs: [] };
  for (const box of row.boxes) extendSnapIndex(chunked, [box], []);
  for (const point of row.points) extendSnapIndex(chunked, [], [point]);
  const appended: SnapIndex = { runs: [] };
  for (const box of row.boxes) appendSnapIndex(appended, snapIndex([box], []));
  appendSnapIndex(appended, snapIndex([], row.points));
  for (const index of [snapIndex(row.boxes, row.points), chunked, appended]) {
    const actual = snap(index, row.anchors as [number[], number[]], row.grid, row.tolerance, row.zoom, (row as { moving?: number[] }).moving ?? null);
    expect(actual.delta).toEqual(delta as [number, number]);
    expect(actual.guides).toEqual(guides as [number, number, number, number][]);
  }
});

test("snapping 10,000 boxes agrees with a d3-array search over every candidate", () => {
  let seed = 7;
  const random = (limit: number) => (seed = (seed * 48271) % 2147483647) % limit;
  const boxes = Array.from({ length: 10_000 }, () => [random(100_000), random(100_000), 2 * random(50), 2 * random(50)]);
  const index = snapIndex(boxes, []);
  const lines = [0, 1].map(axis => boxes.flatMap(box => [box[axis]!, box[axis]! + box[axis + 2]! / 2, box[axis]! + box[axis + 2]!]));
  for (let turn = 0; turn < 50; turn++) {
    const anchors: [number[], number[]] = [[random(100_000) + 0.25], [random(100_000) + 0.25]];
    const actual = snap(index, anchors, null, 6, 1);
    for (const axis of [0, 1] as const) {
      const value = anchors[axis][0]!;
      const nearest = least(lines[axis]!, (a, b) => ascending(Math.abs(a - value), Math.abs(b - value)) || ascending(a, b))!;
      expect(actual.delta[axis]).toBe(Math.abs(nearest - value) <= 6 ? nearest - value : 0);
    }
  }
});
