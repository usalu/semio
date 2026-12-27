import { expect, test } from "bun:test";
import Ajv from "ajv";

import outlineSchema from "../../🌳️selection-outline/🧬️.json";
import fixture from "../🧫️fixtures/🚚️canvas2d-scene-lanes/🔣️.json";
import { CANVAS2D_SCENE_LANES, canvas2dFoldedLayersJson, canvas2dSceneFromLanes } from "../../🛤️lanes/🟦️.ts";

test("canvas scene lanes match their language-neutral schema, the overlay included", () => {
  expect(CANVAS2D_SCENE_LANES).toEqual<typeof fixture.lanes>(fixture.lanes);
  expect(CANVAS2D_SCENE_LANES.filter((lane) => lane.overlay).map((lane) => lane.lane)).toEqual(["overlayLayers"]);
  expect(fixture.roundTrip.spine.lanes.some((ref) => ref.lane === "overlayLayers")).toBe(false);
});

test("the overlay layers fold on top of the structure layers", () => {
  for (const { layers, overlay, folded } of fixture.foldedLayers.cases) expect(canvas2dFoldedLayersJson(layers, overlay)).toBe(folded);
});

test("an assembled scene carries the folded layers and no separate overlay", () => {
  const spine = { cameraX: 0, cameraY: 0, zoom: 1, layersJson: "[]" };
  const texts = new Map([
    ["framework.scene.canvas2d.layers", '[{"id":"a"}]'],
    ["framework.scene.canvas2d.overlayLayers", '[{"id":"sel-node-n1","overlay":true}]'],
  ]);
  const scene = canvas2dSceneFromLanes(spine, texts);
  expect(scene.layersJson).toBe('[{"id":"a"},{"id":"sel-node-n1","overlay":true}]');
  expect(scene).not.toHaveProperty("overlayLayersJson");
});

test("selection paging restores an independent outline without changing drawing layers", () => {
  const spine = { cameraX: 0, cameraY: 0, zoom: 1, layersJson: "[]" };
  const validate = new Ajv().compile(outlineSchema);
  for (const outline of fixture.outlinePaging.pages) {
    const text = JSON.stringify(outline);
    const scene = canvas2dSceneFromLanes(spine, new Map([
      ["framework.scene.canvas2d.layers", fixture.outlinePaging.layers],
      ["framework.scene.canvas2d.selectionOutline", text],
    ]));
    expect(validate(outline)).toBe(true);
    expect(scene.selectionOutlineJson).toBe(text);
    expect(scene.layersJson).toBe(fixture.outlinePaging.layers);
  }
});

test("outline paging routes are exclusive and carry their required values", () => {
  const validate = new Ajv().compile(outlineSchema);
  const outline = fixture.outlinePaging.pages[0]!;
  const page = { anchor: "a", step: 1, domainId: "options", granularity: "option", keep: ["unit:mm"] };
  expect(validate({ ...outline, page })).toBe(true);
  expect(validate({ ...outline, page: { ...page, action: "page" } })).toBe(false);
  expect(validate({ ...outline, page: { anchor: "a", step: 1, domainId: "options" } })).toBe(false);
  expect(validate({ ...outline, total: -1 })).toBe(false);
});
