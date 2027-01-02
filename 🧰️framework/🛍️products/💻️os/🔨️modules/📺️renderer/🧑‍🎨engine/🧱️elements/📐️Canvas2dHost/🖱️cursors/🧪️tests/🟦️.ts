/** 🧪️ A parked pointer sees newly published crop handles without paying for idle layout reads. */
import { expect, test } from "bun:test";
import { createCanvasCursorTrackerV1, type CanvasCursorZoneV1 } from "../🟦️.ts";
import fixture from "./🧫️fixture.json" with { type: "json" };

test("ordinary movement reads no layout and parked crop handles still update", () => {
  let reads = 0, writes = 0, cursor = "";
  let camera = { ...fixture.camera };
  let zones: readonly CanvasCursorZoneV1[] = [];
  const host = {
    style: { get cursor() { return cursor; }, set cursor(value: string) { cursor = value; writes++; } },
    getBoundingClientRect: () => { reads++; return fixture.rect; },
  } as unknown as HTMLElement;
  const tracker = createCanvasCursorTrackerV1(() => host, () => camera, () => zones);
  for (let index = 0; index < fixture.uncoveredMoves; index++) tracker.move(fixture.point[0]! - index, fixture.point[1]!);
  const x = fixture.point[0]!, y = fixture.point[1]!;
  tracker.move(x, y);
  expect([reads, writes, cursor]).toEqual([fixture.expected.ordinaryReads, fixture.expected.ordinaryWrites, ""]);
  zones = [fixture.zone];
  tracker.refresh();
  expect([reads, writes, cursor]).toEqual([fixture.expected.activationReads, fixture.expected.activationWrites, fixture.zone.cursor]);
  tracker.move(x + 1, y);
  tracker.refresh();
  expect(writes).toBe(fixture.expected.activationWrites);
  camera = { ...camera, x: camera.x + 10 };
  tracker.refresh();
  expect([writes, cursor]).toEqual([fixture.expected.totalWrites, ""]);
  tracker.leave();
  expect(writes).toBe(fixture.expected.totalWrites);
});
