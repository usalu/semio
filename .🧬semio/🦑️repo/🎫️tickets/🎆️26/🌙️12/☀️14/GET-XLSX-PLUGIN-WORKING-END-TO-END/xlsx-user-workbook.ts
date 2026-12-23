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
export type Sheet = { name: string; cells: Cell[]; columnWidth?: number; protected?: boolean };
export type Format = { numFmtId?: number; formatCode?: string; unlocked?: boolean };
export type Style = { bold?: boolean; italic?: boolean; fill?: string; border?: string };
export type Expectation = {
  sheetNames: string[];
  cells?: Record<string, Value>;
  cached?: Record<string, Value>;
  numberFormats?: Record<string, string>;
  empty?: string[];
  exactSheets?: string[];
  arrays?: { sheet: string; ref: string; formula: string; cached?: Value[] }[];
  contains?: Record<string, string>;
  dates?: Record<string, string>;
  columnWidths?: Record<string, number>;
  hiddenColumns?: Record<string, string[]>;
  hiddenRows?: Record<string, number[]>;
  freeze?: Record<string, string | null>;
  merged?: Record<string, string[]>;
  styles?: Record<string, Style>;
  tables?: Record<string, Record<string, string>>;
  autoFilter?: Record<string, string | null>;
  comments?: Record<string, string>;
  links?: Record<string, string>;
  conditional?: Record<string, { range: string; type: string; operator?: string; formula?: string[] }[]>;
  validations?: Record<string, { range: string; type: string; formula1?: string }[]>;
  protected?: string[];
};

/** 🧾️ What a delimited export must hold. */
export type Delimited = { rows: string[][]; separator: string };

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
  const columns = sheet.columnWidth === undefined ? "" : `<cols><col min="1" max="${Math.max(...sheet.cells.map(cell => position(cell.ref).column)) + 1}" width="${sheet.columnWidth}" customWidth="1"/></cols>`;
  return `<worksheet xmlns="${main}">${columns}<sheetData>${body}</sheetData>${sheet.protected ? '<sheetProtection sheet="1" objects="1" scenarios="1"/>' : ""}</worksheet>`;
}

/** 🧵️ A Transitional workbook from plain cell lists; `Cell.style` n names the n-th entry of `formats` (one-based, 0 is General). */
export function workbook(sheets: readonly Sheet[], formats: readonly Format[] = []): Uint8Array {
  const custom: string[] = [];
  const styles = formats.map(format => {
    if (format.formatCode === undefined) return { id: format.numFmtId ?? 0, unlocked: format.unlocked };
    custom.push(`<numFmt numFmtId="${164 + custom.length}" formatCode="${escape(format.formatCode)}"/>`);
    return { id: 163 + custom.length, unlocked: format.unlocked };
  });
  const xf = ({ id, unlocked }: { id: number; unlocked?: boolean | undefined }) => `<xf numFmtId="${id}" fontId="0" fillId="0" borderId="0" xfId="0"${id ? ' applyNumberFormat="1"' : ""}${unlocked ? ' applyProtection="1"><protection locked="0"/></xf>' : "/>"}`;
  const parts: Record<string, string> = {
    "[Content_Types].xml": `<Types xmlns="${packages}/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="${content}.sheet.main+xml"/>${sheets.map((_, index) => `<Override PartName="/xl/worksheets/sheet${index + 1}.xml" ContentType="${content}.worksheet+xml"/>`).join("")}<Override PartName="/xl/styles.xml" ContentType="${content}.styles+xml"/></Types>`,
    "_rels/.rels": `<Relationships xmlns="${packages}/relationships"><Relationship Id="rId1" Type="${relations}/officeDocument" Target="xl/workbook.xml"/></Relationships>`,
    "xl/workbook.xml": `<workbook xmlns="${main}" xmlns:r="${relations}"><sheets>${sheets.map((sheet, index) => `<sheet name="${escape(sheet.name)}" sheetId="${index + 1}" r:id="rId${index + 1}"/>`).join("")}</sheets></workbook>`,
    "xl/_rels/workbook.xml.rels": `<Relationships xmlns="${packages}/relationships">${sheets.map((_, index) => `<Relationship Id="rId${index + 1}" Type="${relations}/worksheet" Target="worksheets/sheet${index + 1}.xml"/>`).join("")}<Relationship Id="rId${sheets.length + 1}" Type="${relations}/styles" Target="styles.xml"/></Relationships>`,
    "xl/styles.xml": `<styleSheet xmlns="${main}">${custom.length ? `<numFmts count="${custom.length}">${custom.join("")}</numFmts>` : ""}<fonts count="1"><font><sz val="11"/><name val="Calibri"/></font></fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="${styles.length + 1}">${[{ id: 0 }, ...styles].map(xf).join("")}</cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>`,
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

/** 🧮️ A worksheet from rows of values starting at A1; a text starting with `=` is a formula, `null` leaves the cell out. */
export const rowCells = (rows: readonly (readonly (Value | null)[])[]): Cell[] =>
  rows.flatMap((row, at) => row.flatMap((value, column): Cell[] => (value === null ? [] : [typeof value === "string" && value.startsWith("=") ? { ref: `${columnName(column)}${at + 1}`, formula: value.slice(1) } : { ref: `${columnName(column)}${at + 1}`, value }])));

/** 🪟️ The dense numeric worksheet of the screen journey, `row * 100 + column`, with narrow columns. */
export function screenWorkbook(): Uint8Array {
  const { rows, columns, columnWidth } = fixture.screen;
  return workbook([{ name: "Screen", columnWidth, cells: rowCells(Array.from({ length: rows }, (_, row) => Array.from({ length: columns }, (_, column) => (row + 1) * 100 + column))) }]);
}

/** 🔒️ A protected worksheet whose A1 is locked and whose B1 is not. */
export const protectedWorkbook = () => workbook([{ name: "Guarded", protected: true, cells: [{ ref: "A1", value: "locked" }, { ref: "B1", value: "open", style: 1 }] }], [{ unlocked: true }]);

/** 🗣️ A number as the grid of a language shows it unformatted. */
export const localized = (locale: Locale, value: Value) => (typeof value === "number" && locale === "de" ? String(value).replace(".", ",") : String(value));

/** 📅️ The local calendar day `days` after `now`, as ISO 8601 and as the format `mm-dd-yy` draws it. */
export function day(now: Date, days = 0): { iso: string; drawn: string } {
  const later = new Date(now.getFullYear(), now.getMonth(), now.getDate() + days);
  const [month, date] = [later.getMonth() + 1, later.getDate()].map(part => String(part).padStart(2, "0"));
  return { iso: `${later.getFullYear()}-${month}-${date}`, drawn: `${month}-${date}-${String(later.getFullYear()).slice(-2)}` };
}

/** 📢️ What the grid's status line reads for a selection given as `A1` or `A1:C3`. */
export function selectionText(locale: Locale, selection: string): string {
  const [from, to] = selection.split(":") as [string, string?];
  if (to === undefined) return from;
  const [a, b] = [position(from), position(to)];
  const values = { range: selection, rows: Math.abs(b.row - a.row) + 1, columns: Math.abs(b.column - a.column) + 1 };
  return fixture.labels[locale].selected.replace(/\{(range|rows|columns)\}/gu, (_, key: keyof typeof values) => String(values[key]));
}

/** 🔭️ The last cell a grid shows: fifty rows and ten columns beyond the used range. */
export const gridEnd = (usedRows: number, usedColumns: number) => `${columnName(usedColumns + 9)}${usedRows + 50}`;

const physicalKeys: Record<string, string> = { "=": "Equal", "-": "Minus", "]": "BracketRight", "/": "Slash", plus: "Shift+Equal", "~": "Backquote" };

/** ⌨️ A declared shortcut (`mod+alt+=`) as the Playwright key press of a platform. */
export function keyPress(declared: string, apple: boolean): string {
  return declared
    .split("+")
    .map(token => {
      if (token === "mod") return apple ? "Meta" : "Control";
      if (token === "ctrl") return "Control";
      if (token === "shift" || token === "alt") return token[0]!.toUpperCase() + token.slice(1);
      if (/^[0-9]$/u.test(token)) return `Digit${token}`;
      if (/^f[0-9]+$/u.test(token)) return token.toUpperCase();
      return physicalKeys[token] ?? token;
    })
    .join("+");
}

/** 🎯️ The journeys a command line names, in registry order: `--only=a,b`, `--failed` (those of the previous results), else all. */
export function selectJourneys(args: readonly string[], names: readonly string[], previous: readonly { journey: string; status: string }[]): string[] {
  const only = args.find(arg => arg.startsWith("--only="))?.slice("--only=".length).split(",");
  const unknown = only?.filter(name => !names.includes(name)) ?? [];
  assert(unknown.length === 0, `unknown journey ${unknown.join(", ")}; known: ${names.join(", ")}`);
  if (only) return names.filter(name => only.includes(name));
  if (!args.includes("--failed")) return [...names];
  const failed = new Set(previous.filter(verdict => verdict.status === "fail").map(verdict => verdict.journey));
  assert(failed.size > 0, "the previous results name no failed journey");
  return names.filter(name => failed.has(name));
}

/** 📐️ Runs openpyxl over a workbook file (`XLSX_ORACLE_PYTHON`, else uv through the repo tool) and fails with what disagrees. */
export function oracle(file: string, expectation: Expectation | Delimited) {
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
