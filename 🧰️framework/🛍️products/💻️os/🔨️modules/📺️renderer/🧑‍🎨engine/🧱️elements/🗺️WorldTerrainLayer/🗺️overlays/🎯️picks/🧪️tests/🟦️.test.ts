import { expect, test } from "bun:test";
import { Box2, Vector2 } from "three";
import { createTerrainPicksV1, type TerrainPickTileV1 } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

test.each(fixture.cases)("$name", ({ box: [west, south, east, north], coverage, ids, gone }) => {
  const picks = createTerrainPicksV1();
  const hide = new Map(Object.entries(fixture.tiles).map(([tile, features]) => [tile, picks.show(tile, features as unknown as TerrainPickTileV1)]));
  if (gone) hide.get(gone)!();
  const oracle = new Box2(new Vector2(west, south), new Vector2(east, north));
  expect([...picks.covered(([x, y]) => oracle.containsPoint(new Vector2(x, y)), coverage as "full" | "partial")].sort()).toEqual(ids);
});
