import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { canvasContentBox, type CanvasSceneNode } from "../../🎨️paint/🟦️.ts";
import fixture from "./🔣️.json";

for (const row of fixture.boundsCases) test(row.name, () => {
  expect(canvasContentBox(row.layers as unknown as CanvasSceneNode[])).toEqual(row.expected);
});

test("dense path bounds agree with SQLite extrema", () => {
  const segments = Array.from({ length: fixture.dense.count }, (_, x) => ({ to: [x, x % 11] }));
  using database = new Database(":memory:");
  const row = database.query<{ left: number; top: number; right: number; bottom: number }, [string]>(
    "select min(json_extract(value, '$.to[0]')) as left, min(json_extract(value, '$.to[1]')) as top, max(json_extract(value, '$.to[0]')) as right, max(json_extract(value, '$.to[1]')) as bottom from json_each(?1)"
  ).get(JSON.stringify(segments))!;
  const expected = [row.left, row.top, row.right, row.bottom];
  expect(expected).toEqual(fixture.dense.expected);
  expect(canvasContentBox([{ segments }] as unknown as CanvasSceneNode[])).toEqual(expected);
});

test("an empty or entirely anchored scope keeps the empty bounds", () => {
  expect(canvasContentBox([])).toEqual([Infinity, Infinity, -Infinity, -Infinity]);
  expect(canvasContentBox([{ viewportAnchored: true, text: {} }] as unknown as CanvasSceneNode[])).toEqual([Infinity, Infinity, -Infinity, -Infinity]);
});
