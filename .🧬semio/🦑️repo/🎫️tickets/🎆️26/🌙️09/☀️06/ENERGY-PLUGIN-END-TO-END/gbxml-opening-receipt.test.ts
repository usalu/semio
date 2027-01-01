import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import schema from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🚪️natural-file-law/opening-receipt.schema.json";
import fixture from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🚪️natural-file-law/opening-receipt.json";

test("the bounded receipt orders skipped and converted openings before routine XML notices", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  using db = new Database(":memory:");
  const rows = db.query(`
    WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i < $ordinaryCount),
    notices AS (SELECT i, 'gbxml.element.ignored' code, 'Material' kind, $ordinaryName name FROM n
      UNION ALL SELECT $ordinaryCount+1, $approximationCode, 'Opening', $approximationName
      UNION ALL SELECT $ordinaryCount+2, $conversionCode, 'Opening', $conversionName
      UNION ALL SELECT $ordinaryCount+3, $openingCode, 'Opening', $openingName),
    classified AS (
      SELECT *, code IN ('gbxml.opening.skipped', 'gbxml.opening.no-geometry') AS omission,
        code = 'gbxml.opening.door-as-window' AS conversion,
        (kind = 'Opening' AND code LIKE 'gbxml.%' OR code IN ('gbxml.opening.skipped', 'gbxml.opening.no-geometry')) AS opening
      FROM notices)
    SELECT name, COUNT(*) OVER () AS total, SUM(opening) OVER () AS openings,
      SUM(omission) OVER () AS omissions, SUM(conversion) OVER () AS conversions
    FROM classified ORDER BY omission DESC, conversion DESC, opening DESC, i LIMIT 8
  `).all({
    $ordinaryCount: fixture.ordinaryCount, $ordinaryName: fixture.ordinaryName,
    $openingCode: fixture.openingCode, $openingName: fixture.openingName,
    $approximationCode: fixture.approximationCode, $approximationName: fixture.approximationName,
    $conversionCode: fixture.convertedDoor.code, $conversionName: fixture.convertedDoor.name,
  }) as { name: string; total: number; openings: number; omissions: number; conversions: number }[];
  expect(rows).toHaveLength(8);
  expect(rows[0]).toEqual({
    name: fixture.openingName, total: fixture.warningCount, openings: fixture.openingCount,
    omissions: fixture.omissionCount, conversions: fixture.doorConversionCount,
  });
  expect(rows[1]?.name).toBe(fixture.convertedDoor.name);
  expect(rows[2]?.name).toBe(fixture.approximationName);
});
