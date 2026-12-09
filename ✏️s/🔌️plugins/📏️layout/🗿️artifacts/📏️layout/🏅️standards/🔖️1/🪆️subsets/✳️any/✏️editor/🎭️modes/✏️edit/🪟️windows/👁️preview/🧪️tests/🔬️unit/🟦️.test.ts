import { expect, test } from "bun:test";
import { parseLayoutPreviewWindowConfig } from "../../🎚️config/🧬️schema/🟦️.ts";
import type { LayoutPreviewViewModel } from "../../🟦️.ts";

test("the preview view-model carries the preview window config and none of the blueprint chrome", () => {
  const config = parseLayoutPreviewWindowConfig({ activePageId: "page-1", camera: { x: 0, y: 0, zoom: 1 }, framing: { revision: 0, minX: 0, minY: 0, maxX: 0, maxY: 0, padding: 0 } });
  const model: LayoutPreviewViewModel = { windowKindId: "layout-preview", bodyKey: "layout.play.preview", surfaceId: "layout.play.preview", config };
  expect(Object.keys(model.config).sort()).toEqual(["activePageId", "camera", "framing"]);
  // @ts-expect-error guides are Blueprint window state, not Preview state
  expect(model.config.showGuides).toBeUndefined();
});
