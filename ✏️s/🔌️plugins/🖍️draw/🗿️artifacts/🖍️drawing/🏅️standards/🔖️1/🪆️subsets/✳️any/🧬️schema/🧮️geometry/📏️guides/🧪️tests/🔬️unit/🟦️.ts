/** 📏️ Guide cases shared with Rust; d3-array independently picks the nearest unlocked guide. */
import { expect, test } from "bun:test";
import { least } from "d3-array";
import fixture from "../../../../../🧪️tests/🧫️fixtures/🧮️geometry/📏️guides/🔣️.json";
import { snap, SNAP_TOLERANCE_PX } from "../../../🧲️snapping/🟦️.ts";
import { GUIDE_GRAB_PX, guideHit, guidePosition, guideSnapIndex, type GuideLine } from "../../🟦️.ts";

const guides = fixture.guides as GuideLine[];

test("positions", () => {
  for (const row of fixture.position) expect(guidePosition(row.axis as 0 | 1, row.world as [number, number], row.whole)).toBe(row.expected);
});

for (const row of fixture.hit) test(`hit: ${row.name}`, () => {
  const point = row.point as [number, number];
  expect(guideHit(guides, point, row.zoom)).toBe(row.expected);
  const candidates = guides.map((guide, index) => ({ index, locked: guide.locked, distance: Math.abs(point[guide.axis] - guide.position) })).filter(guide => !guide.locked && guide.distance <= GUIDE_GRAB_PX / row.zoom).reverse();
  expect(least(candidates, guide => guide.distance)?.index ?? null).toBe(row.expected);
});

test("guides are snap candidates", () => {
  const index = guideSnapIndex(guides, fixture.lines.region as [number, number, number, number]);
  expect(index.runs).toHaveLength(1);
  expect(index.runs[0]!.lines[0].map(line => line[0])).toEqual(fixture.lines.x.map(line => line[0]!).sort((a, b) => a - b));
  expect(fixture.snap.tolerance).toBe(SNAP_TOLERANCE_PX);
  expect(snap(index, fixture.snap.anchors as [number[], number[]], null, fixture.snap.tolerance, fixture.snap.zoom).delta).toEqual(fixture.snap.delta as [number, number]);
});
