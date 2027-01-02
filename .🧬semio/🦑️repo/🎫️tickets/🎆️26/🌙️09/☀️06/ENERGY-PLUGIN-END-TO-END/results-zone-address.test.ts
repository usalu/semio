import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
const paths = ["✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🦀️.rs","✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🧪️tests/🧫️fixtures/zone-address.json","✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🧪️tests/🧫️fixtures/zone-address.schema.json"];
const fixture = JSON.parse(readFileSync(paths[1], "utf8"));
const schema = JSON.parse(readFileSync(paths[2], "utf8"));

test("the selected run scope agrees with an independent SQLite zone lookup", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const db = new Database(":memory:");
  try {
    const select = db.query(`WITH RECURSIVE zone(number) AS (
      SELECT 1 WHERE ?2 >= 1
      UNION ALL SELECT number + 1 FROM zone WHERE number < ?2
    )
    SELECT CASE
      WHEN ?1 = 0 AND ?3 <> 'balance' THEN 'building'
      WHEN NOT EXISTS (SELECT 1 FROM zone) AND ?3 = 'balance' THEN 'empty'
      ELSE COALESCE((SELECT 'zone-' || number FROM zone
        WHERE number = CASE WHEN ?3 = 'balance' AND ?1 = 0 THEN 1 ELSE ?1 END), 'missing')
    END AS scope`);
    for (const row of fixture) expect(select.get(row.requested, row.zones, row.section)).toEqual({scope: row.expected});
  } finally { db.close(); }
});

test("unavailable addresses guard both the chart trace and the balance table before rendering", () => {
  const source = readFileSync(paths[0], "utf8");
  const guard = source.indexOf("if zone.is_some_and(|index| index >= figures.zones.len())");
  expect(guard).toBeGreaterThan(-1);
  expect(source.indexOf("report::traces(figures, zone, locale)", guard)).toBeGreaterThan(guard);
  expect(source.indexOf("Section::Balance => body.table = zone.and_then", guard)).toBeGreaterThan(guard);
  expect(source).toContain('children.push(line("zone-notice", notice)?)');
  expect(source).toContain("Diese Zonennummer liegt außerhalb der Ergebnisse.");
  expect(source).toContain("Dieser Lauf enthält keine Zonenergebnisse.");
});
