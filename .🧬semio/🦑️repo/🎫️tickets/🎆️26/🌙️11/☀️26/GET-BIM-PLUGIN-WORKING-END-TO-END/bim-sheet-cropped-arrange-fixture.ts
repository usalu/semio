import assert from "node:assert/strict";

export const sheetArrangeViewportV1 = "vp-plans-plan-st-ground";
export const sheetArrangeCropV1 = Object.freeze({ min: { x: -0.185, y: -5.385 }, max: { x: 10.185, y: 8.185 } });

/** 🧱 Creates an isolated one-viewport House input while keeping native plan geometry and annotations. */
export function sheetArrangeFixtureV1(input: any) {
  const model = structuredClone(input), row = model?.viewports?.[sheetArrangeViewportV1], view = model?.views?.["v-plan-st-ground"], sheet = model?.sheets?.["sh-plans"];
  assert.ok(row && row.sheet === "sh-plans" && row.view === "v-plan-st-ground" && row.scale === 100, "Unexpected House viewport");
  assert.deepEqual(row.crop, sheetArrangeCropV1);
  assert.ok(row.position?.x === 143.70000000000002 && row.position?.y === 20 && view?.kind === "Plan" && view.storey === "st-ground", "Unexpected House plan placement");
  assert.ok(!view.colour_fill && !view.symbol_legend && !view.template && !view.detail_of && sheet?.paper?.Iso?.size === "A2" && sheet.orientation === "Landscape", "Expected an unlegended A2 landscape plan");
  assert.ok(model.text_notes?.["note-g-site"]?.text === "Check the plinth level on site", "Expected an authored plan annotation");
  model.viewports = { [sheetArrangeViewportV1]: row };
  return model;
}
