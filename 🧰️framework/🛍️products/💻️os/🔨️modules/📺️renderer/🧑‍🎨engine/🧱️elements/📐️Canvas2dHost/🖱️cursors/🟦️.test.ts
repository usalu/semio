// @vitest-environment jsdom
import { expect, it } from "vitest";
import { leastIndex } from "d3-array";
import { createCanvasCursorTrackerV1 } from "./🟦️.ts";
import fixture from "./🧪️tests/🔣️.json" with { type: "json" };

it("updates the crop cursor when zones and camera change without pointer movement", () => {
  const host = document.createElement("div");
  const { left, top, width, height } = fixture.bounds;
  host.getBoundingClientRect = () => ({ left, top, right: left + width, bottom: top + height, width, height, x: left, y: top, toJSON: () => ({}) });
  let camera = { x: 0, y: 0, zoom: 1 };
  let zones = [{ ...fixture.zone }];
  const tracker = createCanvasCursorTrackerV1(() => host, () => camera, () => zones);
  const expected = () => { const distances=zones.map(zone=>Math.hypot(zone.x-camera.x,zone.y-camera.y)); const at=leastIndex(distances); return at>=0&&distances[at]!<=zones[at]!.radius?zones[at]!.cursor:""; };
  tracker.move(fixture.pointer[0]!, fixture.pointer[1]!);
  expect(host.style.cursor).toBe(expected());
  zones=[];tracker.refresh();expect(host.style.cursor).toBe(expected());
  zones=[{ ...fixture.zone }];tracker.refresh();expect(host.style.cursor).toBe(expected());
  camera={x:fixture.shiftedCameraX,y:0,zoom:1};tracker.refresh();expect(host.style.cursor).toBe(expected());
  camera={x:0,y:0,zoom:1};tracker.leave();tracker.refresh();expect(host.style.cursor).toBe("");
  tracker.move(fixture.outside[0]!,fixture.outside[1]!);expect(host.style.cursor).toBe("");
});
