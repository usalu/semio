/** 📏️ Ruler guide drag cases shared with Rust; d3-scale independently maps screen pixels to document units. */
import { expect, test } from "bun:test";
import { scaleLinear } from "d3-scale";
import fixture from "./🔣️.json";
import { canvasGuideEnterV1, canvasGuideEntryV1, canvasGuideMoveV1, canvasGuidePressV1, canvasGuideReleaseV1, type CanvasGuideSceneV1 } from "../🟦️.ts";

for (const row of fixture.cases) test(row.name, () => {
  const scene = { ...fixture.scene, ...row.scene } as CanvasGuideSceneV1;
  let drag = canvasGuidePressV1(row.press, scene);
  expect(drag !== null).toBe(row.grabbed);
  if (drag === null) return;
  for (const pointer of row.moves) drag = canvasGuideMoveV1(drag, pointer, scene);
  expect(canvasGuideReleaseV1(drag)).toEqual(row.command as never);
  const last = row.moves.at(-1);
  if (!last || last.shift || drag.discard) return;
  const size = drag.axis === "x" ? scene.width : scene.height, centre = scene.camera[drag.axis], half = size / (2 * scene.camera.zoom);
  expect(drag.position).toBeCloseTo(scaleLinear([0, size], [centre - half, centre + half])(last[drag.axis]), 9);
});

for (const row of fixture.entries) test(row.name, () => {
  const entry = canvasGuideEntryV1(row, fixture.scene as CanvasGuideSceneV1);
  expect(entry !== null).toBe(row.opened);
  if (entry) expect(canvasGuideEnterV1(entry, row.text)).toEqual(row.command as never);
});
