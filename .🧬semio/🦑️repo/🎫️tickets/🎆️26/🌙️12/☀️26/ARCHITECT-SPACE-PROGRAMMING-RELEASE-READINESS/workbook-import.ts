import feedback from "../../../../../../../✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/🔣️xlsx-import-feedback.json" with { type: "json" };
import { strToU8, zipSync } from "fflate";
import { XMLBuilder } from "fast-xml-parser";

const packageRelationships = "http://schemas.openxmlformats.org/package/2006/relationships";
const documentRelationships = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const worksheetNamespace = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const mimePrefix = "application/vnd.openxmlformats-officedocument.spreadsheetml";
const xml = new XMLBuilder({ ignoreAttributes: false });

function createWorkbook(sheet: "registers" | "elements", entries: readonly (readonly string[])[]): Uint8Array {
  const rows = entries.map((values, index) => {
    const row = index + 1;
    return {
      "@_r": row,
      c: values.map((text, column) => ({
        "@_r": `${"ABC"[column]}${row}`,
        "@_t": "inlineStr",
        is: { t: { "@_xml:space": "preserve", "#text": text } },
      })),
    };
  });

  const files = {
    "[Content_Types].xml": `<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
      <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
      <Default Extension="xml" ContentType="application/xml"/>
      <Override PartName="/xl/workbook.xml" ContentType="${mimePrefix}.sheet.main+xml"/>
      <Override PartName="/xl/worksheets/sheet1.xml" ContentType="${mimePrefix}.worksheet+xml"/>
    </Types>`,
    "_rels/.rels": `<Relationships xmlns="${packageRelationships}">
      <Relationship Id="rId1" Type="${documentRelationships}/officeDocument" Target="xl/workbook.xml"/>
    </Relationships>`,
    "xl/workbook.xml": `<workbook xmlns="${worksheetNamespace}" xmlns:r="${documentRelationships}">
      <sheets><sheet name="${sheet}" sheetId="1" r:id="rId1"/></sheets>
    </workbook>`,
    "xl/_rels/workbook.xml.rels": `<Relationships xmlns="${packageRelationships}">
      <Relationship Id="rId1" Type="${documentRelationships}/worksheet" Target="worksheets/sheet1.xml"/>
    </Relationships>`,
    "xl/worksheets/sheet1.xml": xml.build({ worksheet: {
      "@_xmlns": worksheetNamespace,
      sheetData: { row: rows },
    } }),
  };
  return zipSync(Object.fromEntries(Object.entries(files).map(([path, text]) => [path, strToU8(text)])));
}

/** 📥 Creates one normal register update for the browser interchange checks. */
export function createRegisterWorkbook(id: string, name: string): Uint8Array {
  return createWorkbook("registers", [["register", "id", "name"], ["elements", id, name]]);
}

/** 🪪 Repeats one existing identity behind two distinct first-column IDs. */
export function createAmbiguousIdentityWorkbook(id: string, name: string): Uint8Array {
  return createWorkbook("elements", [
    ["id", "name", "id"],
    ["ambiguous-first-id", name, id],
    ["ambiguous-second-id", name + " (second row)", id],
  ]);
}

/** 🪪️ Creates one typed row with two conflicting values for the same property. */
export function createDuplicateFieldWorkbook(id: string, first: string, second: string): Uint8Array {
  return createWorkbook("elements", [["id", "name", "name"], [id, first, second]]);
}

/** 🌐️ Returns the exact expected notice for a browser workbook fixture in the selected language. */
export function requireWorkbookRefusalV1(file: string, locale: string): string {
  const language = locale.split("-")[0];
  const matches = feedback.cases.filter(row => row.name === file);
  if ((language !== "en" && language !== "de") || matches.length !== 1) throw Error(`No exact workbook refusal for ${file} in ${locale}.`);
  return matches[0]![language];
}
