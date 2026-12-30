import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { JSDOM } from "jsdom";
const base = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base";
const mutation = base + "/🧬️schema/🧬️mutations";
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));

test("pane wire permits only the authored closed restore forms", () => {
 const schema = read(mutation + "/🧊️set-worksheet-pane/🧬️schema/🔣️.json");
 const fixture = read(mutation + "/🧊️set-worksheet-pane/wire-fixture.json");
 const ajv = new Ajv({ strict: false, allErrors: true });
 ajv.addSchema(read(mutation + "/🧭️cell-vacancy-address/🔣️.json"));
 ajv.addSchema(read("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🔣️.json"));
 const validate = ajv.compile(schema);
 for (const value of fixture.valid) expect(validate(value)).toBe(true);
 for (const value of fixture.invalid) expect(validate(value)).toBe(false);
});

test("pane XML fixture preserves cells and other workbook views", () => {
 const parser = new (new JSDOM("").window.DOMParser)();
 const file = base + "/🧬️schema/🔺️diff/🪡️worksheet-cells/pane-fixture.tsv";
 for (const line of readFileSync(file, "utf8").trim().split("\n")) {
  const [id, action, original, expected] = line.split("\t");
  const before = parser.parseFromString(original, "application/xml");
  const after = parser.parseFromString(expected, "application/xml");
  expect(before.querySelector("parsererror")).toBeNull();
  expect(after.querySelector("parsererror")).toBeNull();
  const children = (doc: Document, name: string) => Array.from(doc.getElementsByTagNameNS("*", name));
  expect(children(after, "sheetData")[0].textContent).toBe(children(before, "sheetData")[0].textContent);
  const other = (doc: Document) => children(doc, "sheetView").filter(v => v.getAttribute("workbookViewId") !== "0").map(v => v.outerHTML);
  expect(other(after)).toEqual(other(before));
  const view = children(after, "sheetView").find(v => v.getAttribute("workbookViewId") === "0");
  const pane = view && Array.from(view.children).find(v => v.localName === "pane");
  if (action === "freeze") expect(pane?.getAttribute("state"), id).toBe("frozen");
  else if (id !== "split-is-not-frozen") expect(pane?.getAttribute("state") ?? null, id).not.toBe("frozen");
 }
});
