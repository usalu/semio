// Usage: node verify-position-types.mjs <xsd-directory> <output-directory>
import { execFileSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const plugin = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📑️tender";
const load = (path) => import(pathToFileURL(join(plugin, path)).href);
const [xsd, out] = process.argv.slice(2);
mkdirSync(out, { recursive: true });
const { default: fixture } = await import(pathToFileURL(join(plugin, "🧪️tests/options.json")).href, { with: { type: "json" } });
const { writeXml, writeGaebAlternative, writeXmlOrder, writeGaebBid } = await load("formats/xml.ts");
const { writeReferencedAlternative, readReferencedAlternative } = await load("formats/alternative-reference.ts");
const doc = fixture.document;
const items = doc.items;
const nested = { ...doc, items: [
  { ...items[1], id: "n0" }, items[0], { ...items[1], id: "n1" },
  { ...items[0], id: "s2", code: "01.01", description: "Abschnitt" }, { ...items[1], id: "n2" },
  ...items.slice(2).map((row) => ({ ...row, code: row.code.replace("01.", "01.01.") })), { ...items[1], id: "n3" },
] };
const unpriced = (value) => ({ ...value, tax: 0, items: value.items.map((row) => ({ ...row, price: 0 })) });
const bidder = { name: "Bau AG", street: "Gasse 1", postalCode: "8000", city: "Zürich", country: "CHE" };
const order = { number: "A-1", date: "2026-12-28", owner: { ...bidder, name: doc.client }, contractor: bidder };
const changed = { ...doc, items: items.filter((row) => row.id !== "b").map((row) => (row.id === "d" ? { ...row, provisional: "excluded" } : row)) };
const referenced = writeReferencedAlternative(doc, changed, bidder, "2026-12-28");
console.log("X85 statuses", readReferencedAlternative(doc, referenced).changes.map(({ code, status }) => code + ":" + status).join(" "));
const files = [["referenced", "85", referenced]];
for (const [name, value] of [["flat", doc], ["nested", nested], ["mixed", { ...doc, items: items.map((row) => (row.id === "d" ? { ...row, tax: 7 } : row)) }]]) {
  for (const phase of ["80", "81", "82"]) files.push([name, phase, writeXml(value, "gaeb", phase)]);
  files.push([name, "83", writeXml(unpriced(value), "gaeb", "83")]);
  files.push([name, "84", writeGaebBid(value, bidder)]);
  files.push([name, "85", writeGaebAlternative(value, bidder, "2026-12-28")]);
  files.push([name, "86", writeXmlOrder(value, order)]);
  files.push([name, "87", writeXmlOrder(value, { ...order, confirmation: true })]);
}
let failed = 0;
for (const [name, phase, xml] of files) {
  const path = join(out, `${name}.x${phase}`);
  writeFileSync(path, xml);
  try {
    execFileSync("xmllint", ["--noout", "--schema", join(xsd, `GAEB_DA_XML_${phase}_3.4_2026-09.xsd`), path], { stdio: "pipe" });
    console.log("valid", name, "X" + phase);
  } catch (error) {
    failed++;
    console.log("INVALID", name, "X" + phase, String(error.stderr).split("\n").slice(0, 3).join(" | "));
  }
}
process.exitCode = failed ? 1 : 0;
