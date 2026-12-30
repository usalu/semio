import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { JSDOM } from "jsdom";
import { readFileSync } from "node:fs";

const fixture = JSON.parse(readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📘️workbook-selection/🔗️hyperlink-preview/🔣️projection.json", import.meta.url), "utf8"));
const relationNamespace = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
test("XML hyperlink projection preserves authored identity and ambiguity", () => {
 const dom = new JSDOM(fixture.worksheet, { contentType: "application/xml" });
 const db = new Database(":memory:");
 try {
  db.run("CREATE TABLE links (ordinal INTEGER, ref TEXT, col INTEGER, row INTEGER, id TEXT, location TEXT)");
  const insert = db.prepare("INSERT INTO links VALUES (?, ?, ?, ?, ?, ?)");
  const nodes = [...dom.window.document.getElementsByTagNameNS("http://schemas.openxmlformats.org/spreadsheetml/2006/main", "hyperlink")];
  for (const [ordinal, node] of nodes.entries()) {
   const ref = node.getAttribute("ref")!;
   const parts = /^([a-z]+)([0-9]+)$/i.exec(ref);
   expect(parts).not.toBeNull();
   const col = [...parts![1]!.toUpperCase()].reduce((v, c) => v * 26 + c.charCodeAt(0) - 64, 0) - 1;
   insert.run(ordinal, ref, col, Number(parts![2]), node.getAttributeNS(relationNamespace, "id"), node.hasAttribute("location") ? node.getAttribute("location") : null);
  }
  const rows = db.query("SELECT *, count(*) OVER (PARTITION BY col, row) AS matches FROM links WHERE col != ? ORDER BY ordinal").all(fixture.hiddenColumn) as any[];
  const observed = rows.filter((row, i) => rows.findIndex(other => other.col === row.col && other.row === row.row) === i).map(row => {
   const canonical = String.fromCharCode(65 + row.col) + row.row;
   if (row.matches !== 1) return [canonical, "unavailable", null, null];
   if (row.id === null) return row.location === null ? [canonical, "unavailable", null, null] : [canonical, "workbook", row.location, null];
   if (row.id !== fixture.relationship.id || fixture.relationship.type !== relationNamespace + "/hyperlink") return [canonical, "unavailable", null, null];
   return [canonical, "external", fixture.relationship.target, row.location];
  });
  expect(observed).toEqual(fixture.expected);
  expect(nodes.map(node => node.getAttribute("ref"))).toEqual(["A1","B1","C1","D1","E1","F1","f01","G1"]);
  expect(observed.find(row => row[0] === "A1")![3]).toBeNull();
  expect(observed.find(row => row[0] === "G1")![3]).toBe("");
 } finally { db.close(); dom.window.close(); }
});
