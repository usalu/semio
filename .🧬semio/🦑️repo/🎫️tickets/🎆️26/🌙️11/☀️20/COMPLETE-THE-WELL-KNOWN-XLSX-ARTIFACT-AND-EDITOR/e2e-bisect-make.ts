import {createRequire} from "node:module";
import {writeFileSync} from "node:fs";
import {join} from "node:path";
const root = "/Users/ueli/Documents/semio";
const {zipSync, strToU8} = createRequire(join(root, "🌎️hub/package.json"))("fflate") as typeof import("fflate");
const main = "http://schemas.openxmlformats.org/spreadsheetml/2006/main", rel = "http://schemas.openxmlformats.org/officeDocument/2006/relationships", pkg = "http://schemas.openxmlformats.org/package/2006", ct = "application/vnd.openxmlformats-officedocument.spreadsheetml", head = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n';
const col = (n: number) => String.fromCharCode(65 + n);
function make(rows: number, cols: number, shared: boolean) {
  const strings: string[] = [];
  const cell = (r: number, c: number) => shared ? (strings.push(`v${r}-${c}`), `<c r="${col(c)}${r}" t="s"><v>${strings.length - 1}</v></c>`) : `<c r="${col(c)}${r}" t="inlineStr"><is><t>v${r}-${c}</t></is></c>`;
  const data = Array.from({length: rows}, (_, i) => `<row r="${i + 1}">${Array.from({length: cols}, (_, c) => cell(i + 1, c)).join("")}</row>`).join("");
  const parts: Record<string, string> = {
    "[Content_Types].xml": `<Types xmlns="${pkg}/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="${ct}.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="${ct}.worksheet+xml"/>${shared ? `<Override PartName="/xl/sharedStrings.xml" ContentType="${ct}.sharedStrings+xml"/>` : ""}</Types>`,
    "_rels/.rels": `<Relationships xmlns="${pkg}/relationships"><Relationship Id="rId1" Type="${rel}/officeDocument" Target="xl/workbook.xml"/></Relationships>`,
    "xl/workbook.xml": `<workbook xmlns="${main}" xmlns:r="${rel}"><sheets><sheet name="Big" sheetId="1" r:id="rId1"/></sheets></workbook>`,
    "xl/_rels/workbook.xml.rels": `<Relationships xmlns="${pkg}/relationships"><Relationship Id="rId1" Type="${rel}/worksheet" Target="worksheets/sheet1.xml"/>${shared ? `<Relationship Id="rId3" Type="${rel}/sharedStrings" Target="sharedStrings.xml"/>` : ""}</Relationships>`,
    "xl/worksheets/sheet1.xml": `<worksheet xmlns="${main}"><sheetData>${data}</sheetData></worksheet>`,
  };
  if (shared) parts["xl/sharedStrings.xml"] = `<sst xmlns="${main}" count="${strings.length}" uniqueCount="${strings.length}">${strings.map(s => `<si><t>${s}</t></si>`).join("")}</sst>`;
  return zipSync(Object.fromEntries(Object.entries(parts).map(([k, v]) => [k, strToU8(head + v)])), {level: 6, mtime: new Date(1980, 0, 1)});
}
const extra = (process.env.BISECT_ROWS ?? "").split(",").filter(Boolean).map(r => [`r${r}c3-inline`, Number(r), 3, false] as const);
for (const [name, rows, cols, shared] of [...extra, ["r10c12-inline", 10, 12, false], ["r51c12-inline", 51, 12, false], ["r51c12-shared", 51, 12, true], ["r200c3-inline", 200, 3, false], ["r30c20-inline", 30, 20, false], ["r49c3-inline", 49, 3, false], ["r50c3-inline", 50, 3, false]] as const) writeFileSync(join(import.meta.dir, "🗑️generated/e2e/bisect", name + ".xlsx"), make(rows, cols, shared));
