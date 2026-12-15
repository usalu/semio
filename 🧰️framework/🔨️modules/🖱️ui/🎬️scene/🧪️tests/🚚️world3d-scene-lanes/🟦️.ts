import { expect, test } from "bun:test";

import fixture from "../🧫️fixtures/🚚️world3d-scene-lanes/🔣️.json";
import { DEFAULT_WORLD3D_PRESENTATION, parseWorld3dPresentation } from "../../🌐️world3d/🟦️.ts";
import { WORLD3D_SCENE_LANES, world3dSceneFromLanes } from "../../🛤️lanes/🟦️.ts";
import { sceneOverlayLaneText, sceneOverlayLaneWire } from "../../🚚️lane-contract/🟦️.ts";

test("world scene carriers and presentation match their language-neutral schema", () => {
  expect(WORLD3D_SCENE_LANES.filter((lane) => lane.overlay).map((lane) => lane.lane)).toEqual(["selection"]);
  expect(fixture.roundTrip.spine.lanes.some((ref) => ref.lane === "selection")).toBe(false);
  expect(WORLD3D_SCENE_LANES).toEqual<typeof fixture.lanes>(fixture.lanes);
  expect(parseWorld3dPresentation(undefined)).toEqual(DEFAULT_WORLD3D_PRESENTATION);
  expect(parseWorld3dPresentation(JSON.stringify(fixture.presentation.icon))).toEqual<typeof fixture.presentation.icon>(fixture.presentation.icon);
  for (const invalid of fixture.presentation.rejections) expect(parseWorld3dPresentation(JSON.stringify(invalid))).toEqual(DEFAULT_WORLD3D_PRESENTATION);
});

test("world presentation remains atomic through split and reassembly", () => {
  const spine = fixture.roundTrip.spine;
  const restored = world3dSceneFromLanes(spine, new Map(Object.entries(fixture.roundTrip.laneTexts)));
  expect({ ...restored, lanes: undefined }).toEqual({ ...fixture.roundTrip.assembled, lanes: undefined });
  expect(JSON.parse(restored.presentationJson!)).toEqual(fixture.presentation.icon);
  expect(spine).not.toHaveProperty("presentationJson");
});

test("the overlay carrier wire matches the language-neutral cases and refuses a partial arrival", () => {
  for (const { payload, wire } of fixture.overlayWire.cases) {
    expect(sceneOverlayLaneWire(payload)).toBe(wire);
    expect(sceneOverlayLaneText(wire)).toBe(payload);
  }
  for (const refusal of fixture.overlayWire.refusals) expect(sceneOverlayLaneText(refusal)).toBeUndefined();
});
