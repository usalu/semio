import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { gradeImportedPreview } from "./🐍️example-oracle.mjs";
import law from "./round-trip-preview-cases.json" with { type: "json" };

test("round-trip acceptance requires an imported triangle mesh within the source bounds", () => {
  const db = new Database(":memory:");
  try {
    const expected = law.source;
    const exact = db.query(`SELECT COALESCE(json_extract($got,'$.id') LIKE 'eval-imported-geometry@%'
      AND json_extract($got,'$.triangles') > 0
      AND NOT EXISTS(SELECT 1 FROM json_each($source,'$.min') AS source
        WHERE json_extract($got,'$.bounds.min[' || source.key || ']') IS NULL
          OR abs(json_extract($got,'$.bounds.min[' || source.key || ']') - source.value) > $tolerance)
      AND NOT EXISTS(SELECT 1 FROM json_each($source,'$.max') AS source
        WHERE json_extract($got,'$.bounds.max[' || source.key || ']') IS NULL
          OR abs(json_extract($got,'$.bounds.max[' || source.key || ']') - source.value) > $tolerance), 0) AS ok`);
    for (const row of law.cases) {
      expect(Boolean(exact.get({ $got: JSON.stringify(row.preview), $source: JSON.stringify(expected), $tolerance: expected.tolerance }).ok), row.name).toBe(row.ok);
      expect(gradeImportedPreview(row.preview, expected, expected.tolerance).ok, row.name).toBe(row.ok);
    }
  } finally { db.close(); }
});
