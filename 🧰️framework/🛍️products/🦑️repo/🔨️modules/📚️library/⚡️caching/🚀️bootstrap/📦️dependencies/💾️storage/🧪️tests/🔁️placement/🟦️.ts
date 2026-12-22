import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { priorCheckoutDependencyGenerationV1 } from "../../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

test("recognizes prior checkout endpoints without making them current-store bindings", () => {
  using db = new Database(":memory:");
  const oracle = db.query<{generation:string|null},[string,number]>(`
    WITH input(parts, selected) AS (VALUES(json(?1), ?2)), fields AS (
      SELECT json_extract(parts, '$[0]') container, json_extract(parts, '$[1]') prefix,
             json_extract(parts, '$[2]') head, json_extract(parts, '$[3]') slot,
             json_extract(parts, '$[4]') leaf, json_array_length(parts) extent, selected
      FROM input
    )
    SELECT CASE WHEN selected = 0 AND container = 'j'
      AND length(prefix) = 20 AND prefix NOT GLOB '*[^0-9a-f]*'
      AND ((extent = 3 AND head = 'node_modules')
        OR (extent = 5 AND head = 'w' AND printf('%d', CAST(slot AS INTEGER)) = slot
            AND CAST(slot AS INTEGER) >= 0 AND leaf = 'node_modules'))
      THEN prefix END AS generation
    FROM fields
  `);
  for (const row of fixture.cases) {
    const actual = priorCheckoutDependencyGenerationV1(row.path, row.selected);
    const segments = row.path.replaceAll("\\", "/").split("/");
    expect(actual, row.path).toBe(row.outcome);
    expect(actual, row.path).toBe(oracle.get(JSON.stringify(segments), Number(row.selected))?.generation);
  }
});
