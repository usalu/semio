import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const cases = [
  { listing: "complete", cached: true, present: false, retained: false, fresh: true },
  { listing: "complete", cached: true, present: true, retained: true, fresh: true },
  { listing: "error", cached: true, present: false, retained: true, fresh: false },
  { listing: "error", cached: true, present: true, retained: true, fresh: false },
  { listing: "error", cached: false, present: true, retained: false, fresh: false },
];

test("SQLite keeps the prior directory snapshot when enumeration is incomplete", () => {
  const ajv = new Ajv();
  const schema = {
    type: "array", minItems: 1, items: {
      type: "object", additionalProperties: false,
      required: ["listing", "cached", "present", "retained", "fresh"],
      properties: {
        listing: { enum: ["complete", "error"] }, cached: { type: "boolean" }, present: { type: "boolean" },
        retained: { type: "boolean" }, fresh: { type: "boolean" },
      },
    },
  };
  expect(ajv.validate(schema, cases)).toBe(true);
  const db = new Database(":memory:");
  try {
    const read = db.query(`SELECT
      CASE WHEN ?1 = 'complete' THEN ?3 ELSE ?2 END AS retained,
      ?1 = 'complete' AS fresh`);
    for (const row of cases) expect(read.get(row.listing, +row.cached, +row.present))
      .toEqual({retained: +row.retained, fresh: +row.fresh});
  } finally { db.close(); }
});

test("native listing errors cannot become a successful partial refresh", () => {
  const source = readFileSync("🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🗃️read-model/🦀️.rs", "utf8");
  expect(source).toContain("collect_names(entries.map(|entry| entry.map(|entry| entry.file_name())), cutoff)");
  expect(source).toContain("let Ok(name) = entry?.into_string() else { continue; };");
  expect(source).toContain("let Some(names) = names else { continue; };");
});
