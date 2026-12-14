import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import vectors from "./📋️lane-vectors.json";
import { surfaceKindSceneFromLanes } from "./🟦️.tsx";

test("surface kinds reassemble declared lanes and fold canvas overlays", () => {
  for (const { kind, spine, texts, expected } of vectors) {
    expect(surfaceKindSceneFromLanes(kind, spine, new Map(texts as [string, string][]))).toEqual(expected);
  }
  const db = new Database(":memory:");
  const oracle = db.query("SELECT json_group_array(json(value)) AS layers FROM (SELECT value FROM json_each(?) UNION ALL SELECT value FROM json_each(?))").get('[{"id":1}]', '[{"id":2}]') as { layers: string };
  expect(JSON.parse(oracle.layers)).toEqual(JSON.parse(vectors[1]!.expected.layersJson!));
  db.close();
});
