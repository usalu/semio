/** 🧪️ Blob merge targets against the shared cases; "bounds touch" is checked against `polygon-clipping` overlapping the boxes grown by a hair. */
import { describe, expect, test } from "bun:test";
import polygonClipping, { type Geom } from "polygon-clipping";
import fixture from "../🧫️fixtures/🔣️.json";
import { inverse, type Matrix } from "../../../🟦️.ts";
import { targets, type Box, type Candidate } from "../../🟦️.ts";

const candidates = fixture.candidates as unknown as Candidate[];
const grown = ([x, y, width, height]: Box): Geom => [[[x - 1e-6, y - 1e-6], [x + width + 1e-6, y - 1e-6], [x + width + 1e-6, y + height + 1e-6], [x - 1e-6, y + height + 1e-6]]];

describe("blob merge", () => {
  test("shared cases", () => {
    for (const row of fixture.strokes) expect(targets(candidates, row.fill as unknown as Candidate["fill"] & {}, row.bounds as unknown as Box)).toEqual(row.ids);
    expect(targets(candidates, [1, 0, 0, 1], [Number.NaN, 0, 1, 1])).toEqual([]);
  });
  test("screen points under a rotated, zoomed view meet the same layers", () => {
    const [a, b, c, d, e, f] = inverse(fixture.view.matrix as Matrix)!;
    const points = fixture.view.screen.map(([x, y]) => [a * x! + c * y! + e, b * x! + d * y! + f]);
    const low = [0, 1].map((axis) => Math.min(...points.map((point) => point[axis]!))), high = [0, 1].map((axis) => Math.max(...points.map((point) => point[axis]!)));
    expect(targets(candidates, fixture.view.fill as unknown as Candidate["fill"] & {}, [low[0]!, low[1]!, high[0]! - low[0]!, high[1]! - low[1]!])).toEqual(fixture.view.ids);
  });
  test("touching boxes are the ones polygon-clipping finds overlapping", () => {
    const stroke = fixture.strokes[0]!.bounds as unknown as Box;
    for (const candidate of candidates.filter((each) => each.bounds[2] >= 0)) {
      const reached = targets([{ ...candidate, locked: false, visible: true, stroked: false, plain: true, fill: [1, 0, 0, 1] }], [1, 0, 0, 1], stroke).length === 1;
      expect(reached).toBe(polygonClipping.intersection(grown(candidate.bounds), grown(stroke)).length > 0);
    }
  });
});
