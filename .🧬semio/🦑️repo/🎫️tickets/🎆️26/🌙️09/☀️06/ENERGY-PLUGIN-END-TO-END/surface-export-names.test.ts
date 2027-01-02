import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

test("surface and opening names follow the original result IDs", () => {
  const data = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧮️reduce-and-helpers/🧪️fixtures/surface-export-names.json", "utf8"));
  const schema = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧮️reduce-and-helpers/🧪️fixtures/surface-export-names.schema.json", "utf8"));
  expect(new Ajv().validate(schema, data)).toBe(true);
  const db = new Database(":memory:");
  try {
    db.exec("CREATE TABLE label (id INTEGER, name TEXT, source INTEGER, position INTEGER)");
    const add = db.query("INSERT INTO label VALUES (?, ?, ?, ?)");
    for (const [source, rows] of [data.surfaces, data.openings].entries()) {
      for (const [position, row] of rows.entries()) add.run(row.id, row.name, source, position);
    }
    const lookup = db.query("SELECT COALESCE((SELECT name FROM label WHERE id = ?1 ORDER BY source, position LIMIT 1), '') name");
    for (const row of data.lookup) expect(lookup.get(row.id)).toEqual({name: row.name});
  } finally { db.close(); }
});

test("the normal export indexes native labels once and leaves model revision protection in place", () => {
  const source = readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧮️reduce-and-helpers/🦀️.rs", "utf8");
  expect(source.includes("model.surfaces.native().map")).toBe(true);
  expect(source.includes("model.fenestrations.native().map")).toBe(true);
  expect(source.includes("names.get_or_init(|| surface_result_names(model))")).toBe(true);
  expect(source.includes("ensure_results_export_current")).toBe(true);
});
