import assert from "node:assert/strict";
import { posix } from "node:path";
import { unzipSync, strFromU8 } from "fflate";
import { XMLParser } from "fast-xml-parser";

const xml = new XMLParser({
  ignoreAttributes: false,
  parseTagValue: false,
  trimValues: false,
  isArray: (_, path) => [
    "workbook.sheets.sheet",
    "Relationships.Relationship",
    "worksheet.sheetData.row",
    "worksheet.sheetData.row.c",
    "sst.si",
  ].includes(path),
});

type Cell = {
  "@_r": string;
  "@_t"?: string;
  v?: string;
  is?: XmlString;
};
type XmlString = { t?: string | { "#text"?: string }; r?: XmlString | XmlString[] };
type Sheet = { "@_name": string; "@_r:id": string };
type Relationship = { "@_Id": string; "@_Target": string };

const textOf = (value: XmlString | undefined): string => {
  if (typeof value?.t === "string") return value.t;
  if (value?.t) return value.t["#text"] ?? "";
  const parts = value?.r ? [value.r].flat() : [];
  return parts.map(textOf).join("");
};

function workbookSheet(bytes: Uint8Array, name: string) {
  const files = unzipSync(bytes, { filter: entry => entry.name.startsWith("xl/") && !entry.name.endsWith("/") });
  const read = (path: string) => {
    const file = files[path];
    assert.ok(file, `Workbook is missing ${path}`);
    return xml.parse(strFromU8(file));
  };
  const sheets: Sheet[] = read("xl/workbook.xml").workbook.sheets.sheet;
  const matchingSheets = sheets.filter(sheet => sheet["@_name"] === name);
  assert.equal(matchingSheets.length, 1, `Workbook must contain exactly one ${name} sheet.`);
  const selected = matchingSheets[0]!;
  const relationships: Relationship[] = read("xl/_rels/workbook.xml.rels").Relationships.Relationship;
  const matchingRelations = relationships.filter(relation => relation["@_Id"] === selected["@_r:id"]);
  assert.equal(matchingRelations.length, 1, `Workbook must contain one relationship for its ${name} sheet.`);
  const target = matchingRelations[0]!["@_Target"];
  assert.ok(target, `Workbook has no target for its ${name} sheet.`);
  const sheetPath = posix.resolve("/xl", target).slice(1);
  const rows: { c?: Cell[] }[] = read(sheetPath).worksheet.sheetData.row ?? [];
  const shared: XmlString[] = files["xl/sharedStrings.xml"] ? read("xl/sharedStrings.xml").sst.si ?? [] : [];
  const cellText = (cell: Cell): string => {
    if (cell["@_t"] === "inlineStr") return textOf(cell.is);
    if (cell["@_t"] === "s") return textOf(shared[Number(cell.v)]);
    return cell.v ?? "";
  };
  const column = (cell: Cell) => cell["@_r"].replace(/\d+$/, "");
  return { rows, cellText, column };
}

export function requireWorkbookSpaceName(bytes: Uint8Array, id: string, name: string) {
  const { rows, cellText, column } = workbookSheet(bytes, "elements");
  const headers = rows[0]?.c ?? [];
  const idHeaders = headers.filter(cell => cellText(cell) === "id");
  const nameHeaders = headers.filter(cell => cellText(cell) === "name");
  assert.equal(idHeaders.length, 1, "The elements sheet must have exactly one id column.");
  assert.equal(nameHeaders.length, 1, "The elements sheet must have exactly one name column.");
  const idColumn = column(idHeaders[0]);
  const nameColumn = column(nameHeaders[0]);
  const matches = rows.slice(1).filter(row => {
    const cells = (row.c ?? []).filter(cell => column(cell) === idColumn);
    assert.ok(cells.length <= 1, "An elements row has duplicate id cells.");
    return cells.length === 1 && cellText(cells[0]) === id;
  });
  assert.equal(matches.length, 1, "The elements sheet must contain the edited Space identity exactly once.");
  const names = (matches[0].c ?? []).filter(cell => column(cell) === nameColumn);
  assert.equal(names.length, 1, "The edited Space must have exactly one name cell.");
  assert.equal(cellText(names[0]), name, "The edited Space identity has the wrong name.");
}

/** 📑️ Requires the selected report identity and visible overview in the exported workbook. */
export function requireWorkbookReport(bytes: Uint8Array, id: string, heading: string, bullet: string) {
  const { rows, cellText, column } = workbookSheet(bytes, "reports");
  const headers = rows[0]?.c ?? [];
  const findColumn = (name: string) => {
    const matching = headers.filter(cell => cellText(cell) === name);
    assert.equal(matching.length, 1, `The reports sheet must have exactly one ${name} column.`);
    return column(matching[0]!);
  };
  const idColumn = findColumn("id"), kindColumn = findColumn("kind"), sectionsColumn = findColumn("sections");
  const cellsAt = (row: { c?: Cell[] }, at: string) => (row.c ?? []).filter(cell => column(cell) === at);
  const matches = rows.slice(1).filter(row => {
    const cells = cellsAt(row, idColumn);
    assert.ok(cells.length <= 1, "A report row has duplicate id cells.");
    return cells.length === 1 && cellText(cells[0]!) === id;
  });
  assert.equal(matches.length, 1, "The reports sheet must contain the selected report identity exactly once.");
  const one = (at: string) => {
    const cells = cellsAt(matches[0]!, at);
    assert.equal(cells.length, 1, "The selected report must have exactly one cell for each checked field.");
    return cellText(cells[0]!);
  };
  assert.equal(one(kindColumn), "executiveSummary", "The selected report has the wrong kind.");
  const sections: unknown = JSON.parse(one(sectionsColumn));
  assert.ok(Array.isArray(sections), "The selected report sections must be an array.");
  const overview = sections.filter(section => section !== null && typeof section === "object" && section.heading === heading);
  assert.equal(overview.length, 1, "The selected report must contain its visible overview exactly once.");
  assert.ok(Array.isArray(overview[0].bullets) && overview[0].bullets.includes(bullet), "The selected report must contain its visible space count.");
}
