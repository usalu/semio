import { requireWorkbookRefusalV1 } from "./workbook-import.ts";
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
const root = "✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io";
const fixture = JSON.parse(readFileSync(root + "/🧪️tests/🧫️fixtures/🔣️xlsx-import-feedback.json", "utf8"));
const schema = JSON.parse(readFileSync(root + "/📊️tables/🔣️import-failure.schema.json", "utf8"));
test("workbook failure examples have closed schema and independently rendered German text", () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  expect(validate(fixture)).toBe(true);
  expect(fixture.cases.filter((row: { name: string }) => row.name.startsWith("space-")).map(
    ({ kind, name, sheet, row, column }: { kind: string; name: string; sheet: string; row: number | null; column: number | null }) => [kind, name, sheet, row, column],
  )).toEqual([
    ["duplicateTable", "space-ambiguous-identity.xlsx", "elements", null, null],
    ["formula", "space-uncached-formula.xlsx", "registers", 2, 3],
  ]);
  expect(validate({ cases: [{ ...fixture.cases[2], row: 0 }] })).toBe(false);
  expect(validate({ cases: [{ ...fixture.cases[1], sheet: null }] })).toBe(false);
  const db = new Database(":memory:");
  try {
    for (const row of fixture.cases) {
      let detail: string;
      if (row.kind === "duplicateRegister") detail = "Das Registerblatt enthält mehrere ID-Spalten.";
      else if (row.kind === "duplicateTable") detail = (db.query("select printf(?, ?) as text").get('Die Tabelle "%s" enthält mehrere ID-Spalten.', row.sheet) as { text: string }).text;
      else detail = (db.query("select printf(?, ?, ?, ?) as text").get('Das Tabellenblatt "%s", Zeile %d, Spalte %d enthält eine Formel ohne verwendbares Berechnungsergebnis.', row.sheet, row.row, row.column) as { text: string }).text;
      const output = (db.query("select printf(?, ?, ?) as text").get('Die Datei "%s" konnte nicht importiert werden: %s', row.name, detail) as { text: string }).text;
      expect(output).toBe(row.de);
      let english: string;
      if (row.kind === "duplicateRegister") english = "the register sheet has multiple id columns";
      else if (row.kind === "duplicateTable") english = (db.query("select printf(?, ?) as text").get("table %s has multiple id columns", row.sheet) as { text: string }).text;
      else english = (db.query("select printf(?, ?, ?, ?) as text").get("sheet %s row %d column %d has a formula without a usable cached result", row.sheet, row.row, row.column) as { text: string }).text;
      const headless = (db.query("select printf(?, ?, ?) as text").get('importProgram cannot read "%s": csv error: %s', row.name, english) as { text: string }).text;
      expect(headless).toBe(row.en);
      if (row.name.startsWith("space-")) {
        expect(requireWorkbookRefusalV1(row.name, "en-GB")).toBe(headless);
        expect(requireWorkbookRefusalV1(row.name, "de-CH")).toBe(output);
      }
    }
  } finally { db.close(); }
});

test("browser refusal evidence rejects the wrong file and an unselected language", () => {
  expect(() => requireWorkbookRefusalV1("unknown.xlsx", "de-CH")).toThrow("No exact workbook refusal");
  expect(() => requireWorkbookRefusalV1("space-uncached-formula.xlsx", "fr-CH")).toThrow("No exact workbook refusal");
  expect(() => requireWorkbookRefusalV1("Räume.xlsx", "de-CH")).toThrow("No exact workbook refusal");
});
