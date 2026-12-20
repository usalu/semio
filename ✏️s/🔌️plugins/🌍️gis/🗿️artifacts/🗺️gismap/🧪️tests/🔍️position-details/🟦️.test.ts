import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

const fixture = readFileSync(new URL("../🧫️fixtures/position-details.json", import.meta.url), "utf8");
const panel = new URL("../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs", import.meta.url);

test("position inspector rows preserve the SQLite projection of selected payloads", () => {
  using db = new Database(":memory:");
  const rows = db.query<{ field: string; expected: string | null; actual: string | null }, [string]>(`
    WITH fields(field, property, accepts_text) AS
      (VALUES ('label', 'label', 1), ('longitude', 'lon', 0), ('latitude', 'lat', 0))
    SELECT field,
           json_extract(test.value, '$.expected.' || field) AS expected,
           CASE WHEN json_extract(test.value, '$.selected') = 'position-1'
                 AND CASE WHEN accepts_text
                      THEN json_type(test.value, '$.data.' || property) = 'text'
                      ELSE json_type(test.value, '$.data.' || property) IN ('integer', 'real')
                 END
                THEN CAST(json_extract(test.value, '$.data.' || property) AS TEXT)
           END AS actual
    FROM json_each(?1, '$.cases') AS test CROSS JOIN fields
  `).all(fixture);
  const source = readFileSync(panel, "utf8");
  expect(rows).toHaveLength(12);
  for (const { field, expected, actual } of rows) {
    expect(actual).toBe(expected);
    if (expected !== null) expect(source).toContain(`"gis2d-play-inspector.feature.${field}"`);
  }
});
