import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "../🧫️fixtures/🚚️tiledmap-scene-lanes/🔣️.json";
import { TILEDMAP_SCENE_LANES, tiledMapSceneFromLanes } from "../../🛤️lanes/🟦️.ts";

test("selection lane reconstructs and clears without truncation", () => {
  expect(TILEDMAP_SCENE_LANES).toEqual(fixture.lanes);
  const { assembled, spine, laneTexts } = fixture.roundTrip;
  const texts = new Map(Object.entries(laneTexts));
  const { lanes, ...restored } = tiledMapSceneFromLanes(spine, texts);
  expect(restored).toEqual(assembled);
  expect(lanes).toEqual(spine.lanes);
  const key = "framework.scene.tiledmap.selection";
  const selected = JSON.stringify({ positions: Array.from({ length: 4305 }, (_, i) => "feature-" + i), routes: [], regions: [] });
  texts.set(key, selected);
  const db = new Database(":memory:");
  try {
    expect(db.query("select json_array_length(?, '$.positions') as count").get(tiledMapSceneFromLanes(spine, texts).selectionJson)).toEqual({ count: 4305 });
    texts.set(key, "{}");
    expect(tiledMapSceneFromLanes(spine, texts).selectionJson).toBe("{}");
    texts.delete(key);
    expect(tiledMapSceneFromLanes(spine, texts).selectionJson).toBe("");
  } finally { db.close(); }
});
