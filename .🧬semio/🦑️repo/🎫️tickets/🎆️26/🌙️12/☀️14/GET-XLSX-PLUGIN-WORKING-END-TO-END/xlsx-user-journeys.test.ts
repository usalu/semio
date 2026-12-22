/** 🧪️ The pure parts of the XLSX user journeys without a browser: every generated workbook is read back by openpyxl, and the format expectations agree with `Intl`, `Date` and the plugin's own fixtures.
 * Usage: `bun test ./xlsx-user-journeys.test.ts`. */
import { describe, expect, test } from "bun:test";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { bulkBlock, chainWorkbook, columnName, fixture, formatsWorkbook, largeWorkbook, occupiedCells, oracle, position, tabSeparated, workbook, type Expectation, type Value } from "./xlsx-user-workbook.ts";

const root = resolve(import.meta.dir, "../../../../../../..");
const fixtures = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🔢️number-format");
process.env.XLSX_ORACLE_PYTHON ??= join(root, process.platform === "win32" ? ".venv/Scripts/python.exe" : ".venv/bin/python");

function check(bytes: Uint8Array, expectation: Expectation) {
  const directory = mkdtempSync(join(tmpdir(), "xlsx-user-journeys-"));
  try {
    const file = join(directory, "workbook.xlsx");
    writeFileSync(file, bytes);
    oracle(file, expectation);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

const numeric: Record<number, Intl.NumberFormatOptions> = {
  2: { minimumFractionDigits: 2, maximumFractionDigits: 2, useGrouping: false },
  4: { minimumFractionDigits: 2, maximumFractionDigits: 2 },
  10: { style: "percent", minimumFractionDigits: 2, maximumFractionDigits: 2 },
  39: { minimumFractionDigits: 2, maximumFractionDigits: 2, currencySign: "accounting" },
};

describe("fixture expectations", () => {
  test("decimal formats match Intl", () => {
    for (const format of fixture.formats) {
      const options = format.numFmtId === undefined ? undefined : numeric[format.numFmtId];
      if (!options) continue;
      for (const [locale, tag] of [["en", "en-US"], ["de", "de-DE"]] as const) {
        const text = new Intl.NumberFormat(tag, options).format(Math.abs(format.value)).replace(/\s%/u, "%");
        expect(format.value < 0 ? `(${text})` : text).toBe(format[locale]);
      }
    }
  });

  test("calendar formats match the 1900 date system as Date computes it", () => {
    const at = (serial: number) => new Date(Date.UTC(1899, 11, 30) + Math.round(serial * 86_400_000));
    const iso = (serial: number) => at(serial).toISOString();
    const named = Object.fromEntries(fixture.formats.map(format => [format.name, format]));
    expect(iso(named["custom-date"]!.value).slice(0, 10)).toBe(named["custom-date"]!.en);
    const [year, month, day] = iso(named["custom-date-time"]!.value).slice(0, 10).split("-");
    expect(`${day}.${month}.${year} ${iso(named["custom-date-time"]!.value).slice(11, 16)}`).toBe(named["custom-date-time"]!.de);
    for (const locale of ["en", "de"] as const) {
      const short = new Intl.DateTimeFormat(locale === "de" ? "de-DE" : "en-US", { month: "short", timeZone: "UTC" }).format(at(named["date-month-name"]!.value)).slice(0, 3);
      expect(`${at(named["date-month-name"]!.value).getUTCDate()}-${short}-24`).toBe(named["date-month-name"]![locale]);
    }
    expect(iso(named["clock"]!.value).slice(11, 19)).toBe(named["clock"]!.en);
    expect(iso(named["elapsed"]!.value).slice(14, 19)).toBe(named["elapsed"]!.en.slice(-5));
  });

  test("agree with the plugin's number format fixtures where those hold the same case", () => {
    const read = (name: string) => (existsSync(join(fixtures, name)) ? JSON.parse(readFileSync(join(fixtures, name), "utf8")) : {});
    const cases = [...(read("📊️display.json").cases ?? []), ...(read("custom-calendar.json").cases ?? [])] as { id?: number; formatCode?: string; value: number; en: string; de: string }[];
    let matched = 0;
    for (const format of fixture.formats) {
      const same = cases.find(entry => entry.value === format.value && (format.numFmtId === undefined ? entry.formatCode === format.formatCode : entry.id === format.numFmtId));
      if (!same) continue;
      matched += 1;
      expect([format.en, format.de]).toEqual([same.en, same.de]);
    }
    expect(matched).toBeGreaterThan(0);
  });
});

describe("workbooks as openpyxl reads them", () => {
  test("formats workbook carries values, formulas, cached results and number formats", () => {
    const cells: Record<string, Value> = {}, cached: Record<string, Value> = {}, numberFormats: Record<string, string> = {};
    fixture.formats.forEach((format, index) => {
      const [value, formula] = [`Formats!A${index + 1}`, `Formats!B${index + 1}`];
      numberFormats[value] = numberFormats[formula] = format.code;
      cells[formula] = `=A${index + 1}`;
    });
    fixture.results.forEach((result, index) => {
      cells[`Formats!C${index + 1}`] = `=${result.formula}`;
      cached[`Formats!C${index + 1}`] = result.value;
    });
    check(formatsWorkbook(), { sheetNames: ["Formats"], cells, cached, numberFormats });
  });

  test("chain workbook refers forward to its seed", () => {
    const { links, seed } = fixture.chain;
    check(chainWorkbook(), { sheetNames: ["Chain"], cells: { "Chain!A1": "=A2+1", [`Chain!A${links - 1}`]: `=A${links}+1`, [`Chain!A${links}`]: "=$B$1", "Chain!B1": seed } });
  });

  test("large workbook holds row and column coded numbers up to its last cell", () => {
    const { rows, columns } = fixture.large;
    check(largeWorkbook(), { sheetNames: ["Large"], cells: { "Large!A1": 100, [`Large!${columnName(columns - 1)}${rows}`]: rows * 100 + columns - 1 } });
  });

  test("text, booleans and markup survive, and the check refuses a stray or mistyped cell", () => {
    const bytes = workbook([{ name: "A&B", cells: [{ ref: "A1", value: "<Grüße & \"Zürich\">" }, { ref: "B1", value: true }, { ref: "C1", value: 1 }] }]);
    const cells = { "A&B!A1": "<Grüße & \"Zürich\">", "A&B!B1": true, "A&B!C1": 1 };
    check(bytes, { sheetNames: ["A&B"], cells, exactSheets: ["A&B"] });
    expect(() => check(bytes, { sheetNames: ["A&B"], cells: { "A&B!C1": 1 }, exactSheets: ["A&B"] })).toThrow("unexpected values");
    expect(() => check(bytes, { sheetNames: ["A&B"], cells: { "A&B!B1": 1 } })).toThrow("True != 1");
    expect(() => check(bytes, { sheetNames: ["A&B"], cells: { "A&B!C1": "1" } })).toThrow("!= '1'");
  });
});

describe("bulk block", () => {
  test("overwrites every occupied cell and spells decimals for the locale", () => {
    const refs = new Set(bulkBlock("en").flat().map(cell => cell.ref));
    expect(occupiedCells().every(cell => refs.has(cell.ref))).toBe(true);
    expect([bulkBlock("en")[0]![0]!.text, bulkBlock("de")[0]![0]!.text]).toEqual(["100.5", "100,5"]);
    expect(refs.size).toBe(fixture.bulk.rows * fixture.bulk.columns);
    expect(tabSeparated([["a", "b"], ["c", "d"]])).toBe("a\tb\nc\td");
    expect(position(`${columnName(27)}3`)).toEqual({ row: 3, column: 27 });
  });
});
