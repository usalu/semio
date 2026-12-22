/** 🧪️ Checks exact assembly of an Icon request larger than the fixed scene doc. */
import { readFileSync } from "node:fs";
import { expect, test } from "bun:test";
import { ICON_RENDER_SCENE_LANES, iconRenderSceneFromLanes } from "../../🛤️lanes/🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/🚚️icon-render-lanes/🔣️.json", import.meta.url), "utf8")) as {
  lane: string; bodyKey: string; assetPrefix: string; repeat: number;
};

test("large icon render request is reassembled exactly", () => {
  const request = JSON.stringify({ assetUrl: fixture.assetPrefix + "QUJD".repeat(fixture.repeat), format: "svg" });
  expect(new TextEncoder().encode(request).length).toBeGreaterThan(96 * 1024);
  expect(ICON_RENDER_SCENE_LANES[0]?.bodyKey).toBe(fixture.bodyKey);
  expect(iconRenderSceneFromLanes({ requestJson: "", lanes: [] }, new Map([[fixture.bodyKey, request]])).requestJson).toBe(request);
});
