import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";

import fixture from "../🧫️fixtures/🚚️canvas2d-scene-lanes/🔣️.json";
import { canvas2dSceneFromLanes, canvas2dSceneLaneForBodyKey } from "../../🛤️lanes/🟦️.ts";

test("the scene reconstructs raster sources from the retained lane", () => {
  const { assembled, laneTexts, spine } = fixture.roundTrip;
  const key = "framework.scene.canvas2d.rasterSources";
  const texts = new Map(Object.entries(laneTexts));
  const { lanes, ...restored } = canvas2dSceneFromLanes(spine, texts);
  const db = new Database(":memory:");
  try {
    expect(db.query("SELECT json_extract(?, '$[0][0]') asset, json_extract(?, '$[0][1]') source").get(texts.get(key)!, texts.get(key)!)).toEqual({ asset: "asset", source: "source" });
    expect(canvas2dSceneLaneForBodyKey(key)?.field).toBe("rasterSourcesJson");
    expect(restored).toEqual(assembled);
    expect(lanes).toEqual(spine.lanes);
    texts.delete(key);
    expect(canvas2dSceneFromLanes(spine, texts).rasterSourcesJson).toBeUndefined();
  } finally {
    db.close();
  }
});
