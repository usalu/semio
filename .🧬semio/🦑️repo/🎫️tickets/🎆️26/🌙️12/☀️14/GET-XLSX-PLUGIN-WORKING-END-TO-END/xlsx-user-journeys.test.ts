/** 🧪️ The pure parts of the XLSX user journeys without a browser: every generated workbook is read back by openpyxl, the oracle refuses what disagrees, the format and date expectations agree with `Intl`, `Date` and the plugin's own fixtures, and every label, shortcut, command, panel key, data attribute and notice code the journeys use is declared in the sources.
 * Usage: `bun test ./xlsx-user-journeys.test.ts`; `XLSX_SOURCE_ROOT=<stage>/tree` reads staged sources over the live ones, without it the source laws are skipped until the sources are landed. */
import { describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { bulkBlock, chainWorkbook, columnName, day, fixture, formatsWorkbook, gridEnd, keyPress, largeWorkbook, localized, occupiedCells, oracle, position, protectedWorkbook, rowCells, screenWorkbook, selectJourneys, selectionText, tabSeparated, workbook, type Delimited, type Expectation, type Value } from "./xlsx-user-workbook.ts";

const root = resolve(import.meta.dir, "../../../../../../..");
const fixtures = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🔢️number-format");
process.env.XLSX_ORACLE_PYTHON ??= join(root, process.platform === "win32" ? ".venv/Scripts/python.exe" : ".venv/bin/python");

function check(bytes: Uint8Array, expectation: Expectation | Delimited, name = "workbook.xlsx") {
  const directory = mkdtempSync(join(tmpdir(), "xlsx-user-journeys-"));
  try {
    const file = join(directory, name);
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

describe("workbooks of the new journeys", () => {
  test("rows become values and formulas, protection locks all but the unlocked cell", () => {
    const rows = workbook([{ name: "R", cells: [...rowCells([["a", null, 2], ["=C1*2"]])] }]);
    check(rows, { sheetNames: ["R"], cells: { "R!A1": "a", "R!C1": 2, "R!A2": "=C1*2" }, exactSheets: ["R"] });
    check(protectedWorkbook(), { sheetNames: ["Guarded"], cells: { "Guarded!A1": "locked", "Guarded!B1": "open" }, protected: ["Guarded"] });
    expect(() => check(rows, { sheetNames: ["R"], protected: ["R"] })).toThrow("R protection");
  });

  test("the screen workbook is full up to its last row and column", () => {
    const { rows, columns, columnWidth } = fixture.screen;
    check(screenWorkbook(), { sheetNames: ["Screen"], cells: { "Screen!A1": 100, [`Screen!${columnName(columns - 1)}${rows}`]: rows * 100 + columns - 1 }, columnWidths: { "Screen!A": columnWidth, [`Screen!${columnName(columns - 1)}`]: columnWidth } });
  }, 120_000);
});

/** A workbook with every presentation the oracle reads, written by openpyxl itself. */
const presented = `
import sys, datetime, openpyxl
from openpyxl.styles import Font, PatternFill, Border, Side
from openpyxl.comments import Comment
from openpyxl.formatting.rule import CellIsRule
from openpyxl.worksheet.datavalidation import DataValidation
from openpyxl.worksheet.table import Table
book = openpyxl.Workbook()
sheet = book.active
sheet.title = "S"
for row in [["Item", "Qty"], ["pen", 2], ["pad", 3]]:
    sheet.append(row)
side = Side(style="thin")
sheet["E1"] = "x"
sheet["E1"].font = Font(bold=True)
sheet["E1"].fill = PatternFill("solid", fgColor="FFFFFF00")
sheet["E1"].border = Border(left=side, right=side, top=side, bottom=side)
sheet["F1"] = datetime.date(2026, 12, 22)
sheet["G1"] = "=SUM(B2:B3)"
sheet["H1"].value = "note"
sheet["H1"].comment = Comment("Check me", "a")
sheet["I1"].value = "link"
sheet["I1"].hyperlink = "https://example.com/report"
sheet.column_dimensions["A"].width = 30
sheet.column_dimensions["C"].hidden = True
sheet.row_dimensions[5].hidden = True
sheet.freeze_panes = "A2"
sheet.merge_cells("A7:B7")
sheet.add_table(Table(displayName="Table1", ref="A1:B3"))
sheet.auto_filter.ref = "E1:E3"
sheet.conditional_formatting.add("B2:B3", CellIsRule(operator="greaterThan", formula=["100"]))
rule = DataValidation(type="list", formula1='"Open,Done"')
rule.add("D2:D3")
sheet.add_data_validation(rule)
book.save(sys.argv[1])
`;

describe("the openpyxl oracle", () => {
  const holds: Omit<Expectation, "sheetNames"> = {
    contains: { "S!G1": "B2:B3" },
    dates: { "S!F1": "2026-12-22" },
    columnWidths: { "S!A": 30 },
    hiddenColumns: { S: ["C"] },
    hiddenRows: { S: [5] },
    freeze: { S: "A2" },
    merged: { S: ["A7:B7"] },
    styles: { "S!E1": { bold: true, italic: false, fill: "FFFF00", border: "thin" } },
    tables: { S: { Table1: "A1:B3" } },
    autoFilter: { S: "E1:E3" },
    comments: { "S!H1": "Check me" },
    links: { "S!I1": "https://example.com/report" },
    conditional: { S: [{ range: "B2:B3", type: "cellIs", operator: "greaterThan", formula: ["100"] }] },
    validations: { S: [{ range: "D2:D3", type: "list", formula1: '"Open,Done"' }] },
  };
  const refuses: Omit<Expectation, "sheetNames">[] = [
    { contains: { "S!G1": "C9" } }, { dates: { "S!F1": "2026-12-23" } }, { columnWidths: { "S!A": 12 } }, { hiddenColumns: { S: [] } }, { hiddenRows: { S: [4] } }, { freeze: { S: null } }, { merged: { S: [] } },
    { styles: { "S!E1": { fill: "FF0000" } } }, { styles: { "S!G1": { border: "thin" } } }, { tables: { S: {} } }, { autoFilter: { S: null } }, { comments: { "S!H1": "other" } }, { links: { "S!H1": "x" } },
    { conditional: { S: [] } }, { validations: { S: [{ range: "D2", type: "list" }] } }, { protected: ["S"] },
  ];

  test("reads every presentation it is asked for and refuses each wrong one", () => {
    const directory = mkdtempSync(join(tmpdir(), "xlsx-oracle-"));
    try {
      const file = join(directory, "presented.xlsx");
      const made = spawnSync(process.env.XLSX_ORACLE_PYTHON!, ["-I", "-W", "ignore", "-c", presented, file], { encoding: "utf8" });
      expect([made.status, made.stderr]).toEqual([0, ""]);
      oracle(file, { sheetNames: ["S"], ...holds });
      for (const wrong of refuses) expect(() => oracle(file, { sheetNames: ["S"], ...wrong })).toThrow("openpyxl disagrees");
    } finally {
      rmSync(directory, { recursive: true, force: true });
    }
  }, 120_000);

  test("reads a delimited export in either notation", () => {
    for (const locale of ["en", "de"] as const) {
      const { export: rows, separator } = fixture.csv[locale];
      const text = `\ufeff${rows.map(row => row.map(field => (field.includes(separator) ? `"${field}"` : field)).join(separator)).join("\r\n")}\r\n`;
      const bytes = new TextEncoder().encode(text);
      check(bytes, { rows, separator }, "export.csv");
      expect(() => check(bytes, { rows: rows.slice(1), separator }, "export.csv")).toThrow("openpyxl disagrees");
    }
  });
});

describe("pure journey rules", () => {
  test("selection status, grid end and localized numbers", () => {
    expect([selectionText("en", "B2"), selectionText("en", "B2:C3"), selectionText("de", "A1:A5")]).toEqual(["B2", "B2:C3 selected, 2 × 2 cells", "A1:A5 ausgewählt, 5 × 1 Zellen"]);
    expect(gridEnd(fixture.keyboard.rows, fixture.keyboard.columns)).toBe("M55");
    for (const [locale, tag] of [["en", "en-US"], ["de", "de-DE"]] as const) expect(localized(locale, 6.5)).toBe(new Intl.NumberFormat(tag).format(6.5));
  });

  test("shortcuts become physical key presses of the platform", () => {
    expect([keyPress("mod+alt+=", true), keyPress("mod+alt+-", false), keyPress("ctrl+shift+4", true), keyPress("shift+f2", false), keyPress("mod+shift+l", true)]).toEqual(["Meta+Alt+Equal", "Control+Alt+Minus", "Control+Shift+Digit4", "Shift+F2", "Meta+Shift+l"]);
  });

  test("days are spelled as the format mm-dd-yy draws them", () => {
    const drawn = new Intl.DateTimeFormat("en-US", { year: "2-digit", month: "2-digit", day: "2-digit" });
    for (const [date, add] of [[new Date(2026, 11, 31, 23, 59), 0], [new Date(2026, 11, 28), 7], [new Date(2028, 1, 28), 1]] as const) {
      const later = new Date(date.getFullYear(), date.getMonth(), date.getDate() + add);
      expect(day(date, add).drawn).toBe(drawn.format(later).replaceAll("/", "-"));
      expect(day(date, add).iso).toBe(new Intl.DateTimeFormat("en-CA").format(later));
    }
  });

  test("journeys are selected by name or by the previous failures, in registry order", () => {
    const names = ["a", "b", "c"], previous = [{ journey: "c", status: "fail" }, { journey: "a", status: "pass" }];
    expect(selectJourneys([], names, previous)).toEqual(names);
    expect(selectJourneys(["--only=c,a"], names, previous)).toEqual(["a", "c"]);
    expect(selectJourneys(["--failed"], names, previous)).toEqual(["c"]);
    expect(() => selectJourneys(["--only=d"], names, previous)).toThrow("unknown journey d");
    expect(() => selectJourneys(["--failed"], names, [])).toThrow("no failed journey");
  });

  test("the runner lists the most basic journeys first and the heaviest last", () => {
    const run = spawnSync(process.execPath, [join(import.meta.dir, "xlsx-user-journeys.ts"), "--list"], { encoding: "utf8", cwd: root });
    const names = run.stdout.trim().split("\n");
    expect(run.status).toBe(0);
    expect(names).toEqual([
      "typing", "typing-slow", "typing-past-the-end", "roundtrip", "localized", "selection", "formula-bar",
      "formula-entry", "history", "bulk", "structure", "layout", "formats", "styles", "fill", "find",
      "sort-filter", "tables", "notes", "rules", "protection", "today", "csv", "viewer", "arrays", "chain",
      "window-model", "large", "screen",
    ]);
  }, 60_000);

  test("every English entry has a German one", () => {
    const paired = (value: unknown, path: string): void => {
      if (value === null || typeof value !== "object") return;
      const record = value as Record<string, unknown>;
      if ("en" in record || "de" in record) expect([path, typeof record.de]).toEqual([path, typeof record.en]);
      if (record.en !== null && typeof record.en === "object") expect([path, Object.keys(record.de as object).sort()]).toEqual([path, Object.keys(record.en as object).sort()]);
      for (const [key, child] of Object.entries(record)) paired(child, `${path}.${key}`);
    };
    paired(fixture, "fixture");
  });

  test.skipIf(!overlay && !existsSync(join(root, editor, "🔤️formula-entry/localized-names.json")))("German formulas are the English ones translated by the plugin's names", () => {
    const names = JSON.parse(readFileSync(source(`${editor}/🔤️formula-entry/localized-names.json`), "utf8")).de.functions as Record<string, string>;
    const german = (formula: string) => formula.replace(/[A-Z]+(?=\()/gu, name => names[name] ?? name).replaceAll(",", ";").replace(/(\d)\.(\d)/gu, "$1,$2");
    const pairs: [string, string][] = [
      ...(["sum", "decimal", "broken", "range"] as const).map((key): [string, string] => [fixture.entry.en[key], fixture.entry.de[key]]),
      ...(["sum", "grown", "shrunk"] as const).map((key): [string, string] => [fixture.structure.en[key], fixture.structure.de[key]]),
      [fixture.region.formula.en, fixture.region.formula.de],
      [fixture.today.en.today, fixture.today.de.today],
      [fixture.today.en.later, fixture.today.de.later],
      [fixture.array.dynamic.en, fixture.array.dynamic.de],
    ];
    for (const [en, de] of pairs) expect(german(en)).toBe(de);
  });
});

const overlay = process.env.XLSX_SOURCE_ROOT;
const sourceRoots = [...(overlay ? [resolve(overlay)] : []), root];
const source = (path: string) => join(sourceRoots.find(base => existsSync(join(base, path))) ?? root, path);
const editor = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor";
const declaring = [
  editor,
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧮️cell-grid",
  "🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🧩️content-hosts",
];

/** Every Rust and TypeScript source below the declaring folders, staged files over live ones. */
function declarations(): string {
  const files = new Set<string>();
  const walk = (base: string, path: string) => {
    const full = join(base, path);
    if (!existsSync(full)) return;
    if (!statSync(full).isDirectory()) return void (/\.(rs|tsx?)$/u.test(path) && files.add(path));
    for (const name of readdirSync(full)) if (name !== "🧪️tests") walk(base, `${path}/${name}`);
  };
  for (const base of sourceRoots) for (const path of declaring) walk(base, path);
  return [...files].map(path => readFileSync(source(path), "utf8")).join("\n");
}

describe.skipIf(!overlay && !existsSync(join(root, editor, "🗃️data/view.rs")))("what the journeys use is declared in the sources", () => {
  const text = overlay || existsSync(join(root, editor, "🗃️data/view.rs")) ? declarations() : "";
  const missing = (wanted: readonly string[]) => wanted.filter(entry => !text.includes(entry));

  test("labels in both languages", () => {
    for (const locale of ["en", "de"] as const) expect(missing(Object.values(fixture.labels[locale]).map(label => `"${label.replace(/\{(\w+)\}/gu, "{{$1}}")}`))).toEqual([]);
  });

  test("shortcuts, commands, notice codes and data attributes", () => {
    expect(missing(Object.values(fixture.shortcuts))).toEqual([]);
    expect(missing(fixture.commands.map(id => `"${id}"`))).toEqual([]);
    expect(missing(Object.values(fixture.codes).map(code => `"${code}`))).toEqual([]);
    expect(missing(fixture.attributes)).toEqual([]);
  });

  test("panel keys, written out or built from the panel prefix and a field", () => {
    const built = (key: string) => {
      const [, prefix, field] = /^(xlsx-[a-z]+-)([A-Za-z0-9]+)$/u.exec(key) ?? [];
      return prefix !== undefined && text.includes(`${prefix}{field}`) && text.includes(`input("${field}"`);
    };
    expect(fixture.nodes.filter(key => !text.includes(key) && !built(key))).toEqual([]);
  });
});
