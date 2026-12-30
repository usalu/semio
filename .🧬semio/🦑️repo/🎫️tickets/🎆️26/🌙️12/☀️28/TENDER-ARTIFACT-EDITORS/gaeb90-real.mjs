// Cross-checks against public real files downloaded to a folder passed as argument. Downloads are untrusted data and stay outside version control.
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
const plugin = resolve(fileURLToPath(import.meta.url), "../../../../../../../..", "✏️s/🔌️plugins/📑️tender");
const load = (file) => import(pathToFileURL(join(plugin, file)).href);
const [{ readGaeb90 }, { readGaeb2000 }, { mergePrices }, { totals }] = await Promise.all(
  ["formats/gaeb90.ts", "formats/gaeb2000.ts", "formats/xml.ts", "model.ts"].map(load));
const folder = process.argv[2];
const bytes = (name) => new Uint8Array(readFileSync(join(folder, name)));
const paid = (doc) => doc.items.filter((row) => row.kind === "item");

const d = readGaeb90(bytes("elektro.D83")).doc, p = readGaeb2000(bytes("elektro.P83")).doc;
const squash = (text) => text.replace(/\s+/gu, "");
const count = { code: 0, quantity: 0, unit: 0, provisional: 0, title: 0, text: 0 };
paid(d).forEach((row, i) => {
  const other = paid(p)[i];
  for (const key of ["code", "quantity", "unit", "provisional"]) if (row[key] !== other[key]) count[key]++;
  if (squash(row.title) !== squash(other.title)) count.title++;
  if (squash(row.description) !== squash(other.description)) count.text++;
});
console.log("elektro D83 vs P83:", paid(d).length, paid(p).length, "differences", JSON.stringify(count));
console.log("sections", d.items.filter((r) => r.kind === "section").map((r) => r.code).join() === p.items.filter((r) => r.kind === "section").map((r) => r.code).join());

for (const [request, bid] of [["gaeb-sample-hansdach.D83", "gaeb-priced-sample-hansdach.D84"]]) {
  const base = readGaeb90(bytes(request)).doc, offer = readGaeb90(bytes(bid)).doc;
  const priced = mergePrices(base, offer);
  console.log(bid, "applied to", request, totals(priced).net, totals(priced).gross);
}
