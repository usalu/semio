/** 📗️ Pure parts of the XLSX user journeys: the workbooks they open, the clipboard text they paste and the openpyxl check of what they save.
 * @see ./xlsx-user-journeys.json
 * @see ./xlsx-window-model-oracle.py */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import fixture from "./xlsx-user-journeys.json" with { type: "json" };

export { fixture };
export type Locale = "en" | "de";
export type Value = string | number | boolean;
export type Cell = { ref: string; value?: Value; formula?: string; style?: number };
export type Sheet = { name: string; cells: Cell[] };
export type Expectation = {
  sheetNames: string[];
  cells?: Record<string, Value>;
  cached?: Record<string, Value>;
  numberFormats?: Record<string, string>;
  empty?: string[];
  exactSheets?: string[];
  arrays?: { sheet: string; ref: string; formula: string; cached?: Value[] }[];
};

const root = resolve(import.meta.dir, "../../../../../../..");
const { zipSync, strToU8 } = createRequire(join(root, "🌎️hub/package.json"))("fflate") as typeof import("fflate");
const main = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const relations = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const packages = "http://schemas.openxmlformats.org/package/2006";
const content = "application/vnd.openxmlformats-officedocument.spreadsheetml";

/** 🔤️ The A1 letters of a zero-based column. */
export const columnName = (column: number): string => (column < 26 ? "" : columnName(Math.floor(column / 26) - 1)) + String.fromCharCode(65 + (column % 26));

/** 📍️ Splits an A1 address into its one-based row and zero-based column. */
export function position(ref: string): { row: number; column: number } {
  const match = /^([A-Z]+)([1-9][0-9]*)$/u.exec(ref);
  assert(match, `not a cell address: ${ref}`);
  return { row: Number(match[2]), column: [...match[1]!].reduce((sum, letter) => sum * 26 + letter.charCodeAt(0) - 64, 0) - 1 };
}

const escape = (text: string) => text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");

function cellXml({ ref, value, formula, style }: Cell): string {
  const head = `<c r="${ref}"${style ? ` s="${style}"` : ""}`;
  const kind = typeof value === "boolean" ? "b" : typeof value === "string" ? (formula === undefined ? "inlineStr" : "str") : undefined;
  const open = `${head}${kind ? ` t="${kind}"` : ""}>`;
  const cached = value === undefined ? "" : typeof value === "string" && formula === undefined ? `<is><t xml:space="preserve">${escape(value)}</t></is>` : `<v>${typeof value === "boolean" ? Number(value) : escape(String(value))}</v>`;
  return `${open}${formula === undefined ? "" : `<f>${escape(formula)}</f>`}${cached}</c>`;
}

function sheetXml(sheet: Sheet): string {
  const rows = new Map<number, Cell[]>();
  for (const cell of sheet.cells) {
    const { row } = position(cell.ref);
    rows.set(row, [...(rows.get(row) ?? []), cell]);
  }
  const body = [...rows].sort(([a], [b]) => a - b).map(([row, cells]) => `<row r="${row}">${cells.sort((a, b) => position(a.ref).column - position(b.ref).column).map(cellXml).join("")}</row>`).join("");
  return `<worksheet xmlns="${main}"><sheetData>${body}</sheetData></worksheet>`;
}

/** 🧵️ A Transitional workbook from plain cell lists; `Cell.style` n names the n-th entry of `formats` (one-based, 0 is General). */
export function workbook(sheets: readonly Sheet[], formats: readonly { numFmtId?: number; formatCode?: string }[] = []): Uint8Array {
  const custom: string[] = [];
  const styles = formats.map(format => {
    if (format.formatCode === undefined) return format.numFmtId!;
    custom.push(`<numFmt numFmtId="${164 + custom.length}" formatCode="${escape(format.formatCode)}"/>`);
    return 163 + custom.length;
  });
  const xf = (id: number) => `<xf numFmtId="${id}" fontId="0" fillId="0" borderId="0" xfId="0"${id ? ' applyNumberFormat="1"' : ""}/>`;
  const parts: Record<string, string> = {
    "[Content_Types].xml": `<Types xmlns="${packages}/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="${content}.sheet.main+xml"/>${sheets.map((_, index) => `<Override PartName="/xl/worksheets/sheet${index + 1}.xml" ContentType="${content}.worksheet+xml"/>`).join("")}<Override PartName="/xl/styles.xml" ContentType="${content}.styles+xml"/></Types>`,
    "_rels/.rels": `<Relationships xmlns="${packages}/relationships"><Relationship Id="rId1" Type="${relations}/officeDocument" Target="xl/workbook.xml"/></Relationships>`,
    "xl/workbook.xml": `<workbook xmlns="${main}" xmlns:r="${relations}"><sheets>${sheets.map((sheet, index) => `<sheet name="${escape(sheet.name)}" sheetId="${index + 1}" r:id="rId${index + 1}"/>`).join("")}</sheets></workbook>`,
    "xl/_rels/workbook.xml.rels": `<Relationships xmlns="${packages}/relationships">${sheets.map((_, index) => `<Relationship Id="rId${index + 1}" Type="${relations}/worksheet" Target="worksheets/sheet${index + 1}.xml"/>`).join("")}<Relationship Id="rId${sheets.length + 1}" Type="${relations}/styles" Target="styles.xml"/></Relationships>`,
    "xl/styles.xml": `<styleSheet xmlns="${main}">${custom.length ? `<numFmts count="${custom.length}">${custom.join("")}</numFmts>` : ""}<fonts count="1"><font><sz val="11"/><name val="Calibri"/></font></fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="${styles.length + 1}">${[0, ...styles].map(xf).join("")}</cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>`,
  };
  sheets.forEach((sheet, index) => (parts[`xl/worksheets/sheet${index + 1}.xml`] = sheetXml(sheet)));
  return zipSync(Object.fromEntries(Object.entries(parts).map(([path, xml]) => [path, strToU8(`<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n${xml}`)])), { level: 6, mtime: new Date(1980, 0, 1) });
}

/** 🎨️ One row per format: the styled value in column A, a styled formula with its cached result in column B; column C holds cached boolean, text and unstyled number results. */
export function formatsWorkbook(): Uint8Array {
  const cells = fixture.formats.flatMap((format, index) => [
    { ref: `A${index + 1}`, value: format.value, style: index + 1 },
    { ref: `B${index + 1}`, formula: `A${index + 1}`, value: format.value, style: index + 1 },
  ]);
  const results = fixture.results.map((result, index) => ({ ref: `C${index + 1}`, formula: result.formula, value: result.value }));
  return workbook([{ name: "Formats", cells: [...cells, ...results] }], fixture.formats);
}

/** 🧱️ The cells the bulk journey finds before it pastes. */
export function occupiedCells(): Cell[] {
  const { occupiedRows, occupiedColumns } = fixture.bulk;
  return Array.from({ length: occupiedRows }, (_, row) => Array.from({ length: occupiedColumns }, (_, column) => ({ ref: `${columnName(column)}${row + 1}`, value: (row + 1) * 1000 + column }))).flat();
}

/** 🧊️ The pasted block: decimals in every column but the last, text in the last, spelled for the locale. */
export function bulkBlock(locale: Locale): { ref: string; text: string; value: Value }[][] {
  const { rows, columns } = fixture.bulk;
  return Array.from({ length: rows }, (_, row) => Array.from({ length: columns }, (_, column) => {
    const value = column === columns - 1 ? `item ${row + 1}` : (row + 1) * 100 + column + 0.5;
    return { ref: `${columnName(column)}${row + 1}`, value, text: typeof value === "number" && locale === "de" ? String(value).replace(".", ",") : String(value) };
  }));
}

/** 📋️ Tab-separated clipboard text of rows of fields that need no quoting. */
export const tabSeparated = (rows: readonly (readonly string[])[]) => rows.map(row => row.join("\t")).join("\n");

/** ⛓️ A forward-referencing chain without cached values: `A1 = A2+1` … `A{links} = $B$1`. */
export function chainWorkbook(): Uint8Array {
  const { links, seed } = fixture.chain;
  const cells: Cell[] = Array.from({ length: links }, (_, index) => ({ ref: `A${index + 1}`, formula: index + 1 === links ? "$B$1" : `A${index + 2}+1` }));
  return workbook([{ name: "Chain", cells: [...cells, { ref: "B1", value: seed }] }]);
}

/** 🏔️ A dense numeric worksheet whose cell value is `row * 100 + column`. */
export function largeWorkbook(): Uint8Array {
  const { rows, columns } = fixture.large;
  return workbook([{ name: "Large", cells: Array.from({ length: rows }, (_, row) => Array.from({ length: columns }, (_, column) => ({ ref: `${columnName(column)}${row + 1}`, value: (row + 1) * 100 + column }))).flat() }]);
}

/** 📐️ Runs openpyxl over a workbook file (`XLSX_ORACLE_PYTHON`, else uv through the repo tool) and fails with what disagrees. */
export function oracle(file: string, expectation: Expectation) {
  const expectationFile = `${file}.expect.json`;
  writeFileSync(expectationFile, JSON.stringify(expectation));
  const script = join(import.meta.dir, "xlsx-window-model-oracle.py");
  const python = process.env.XLSX_ORACLE_PYTHON;
  const options = { encoding: "utf8", maxBuffer: 64 * 1024 * 1024, timeout: 300_000 } as const;
  const run = python
    ? spawnSync(python, ["-I", "-W", "ignore", script, file, expectationFile], options)
    : spawnSync("repo", ["tools", "exec", "--light", "uv", "--", "run", "-q", "--no-project", "--with", "openpyxl==3.1.5", "python", "-I", "-W", "ignore", script, file, expectationFile], options);
  if (run.error) throw run.error;
  assert.equal(run.status, 0, `openpyxl disagrees with ${file}: ${run.stdout.slice(0, 1500)} ${run.stderr.slice(0, 500)}`);
}
