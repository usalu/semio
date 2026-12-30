import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath, pathToFileURL } from "node:url";
import { resolve } from "node:path";
import { XMLParser } from "fast-xml-parser";

const tender = pathToFileURL(resolve("✏️s/🔌️plugins/📑️tender") + "/");
const { writeGaeb } = await import(new URL("formats/gaeb.ts", tender));
const { mergePrices, readXml, writeXml } = await import(new URL("formats/xml.ts", tender));
const fixture = JSON.parse(readFileSync(new URL("🧪️tests/gaeb-bid-vat.json", tender), "utf8"));
const estimate = JSON.parse(readFileSync(new URL("🧪️tests/gaeb-vat.json", tender), "utf8"));
const priced = {
  ...estimate.document,
  items: estimate.document.items.map((row) => row.code === fixture.position.code ? { ...row, ...fixture.position } : row),
};
const request = {
  ...priced, tax: 0,
  items: priced.items.map(({ tax, ...row }) => ({ ...row, price: 0 })),
};
const fixturePath = (filename) => fileURLToPath(new URL("🗑️generated/native-ga-bids/" + filename, import.meta.url));

if (process.argv[2] === "prepare") {
  writeFileSync(fixturePath("browser.x83"), writeXml(request, "gaeb", "83", fixture.creationDate));
  writeFileSync(fixturePath("browser.x84"), writeGaeb(priced, "84", fixture.creationDate, fixture.bidder));
} else {
  const nativeRequest = readFileSync(fixturePath("native.x83"), "utf8");
  const nativeBid = readFileSync(fixturePath("native.x84"), "utf8");
  const parser = new XMLParser({ ignoreAttributes: false, attributeNamePrefix: "", parseAttributeValue: false, parseTagValue: false });
  assert.deepEqual(readXml(nativeRequest), request);
  assert.deepEqual(mergePrices(readXml(nativeRequest), readXml(nativeBid)), priced);
  const tree = parser.parse(nativeBid).GAEB.Award;
  assert.deepEqual(tree.CTR.Address, { Name1: fixture.bidder.name, Street: fixture.bidder.street, PCode: fixture.bidder.postalCode, City: fixture.bidder.city });
  const category = tree.BoQ.BoQBody.BoQCtgy;
  assert.deepEqual(Object.fromEntries(category.BoQBody.Itemlist.Item.map((row) => [category.RNoPart + "." + row.RNoPart, Number(row.VAT)])), fixture.ratesByCode);
  for (const { VATPart, ...sums } of [tree.BoQ.BoQInfo.Totals, category.Totals]) {
    assert.deepEqual(sums, fixture.groups["01"]);
    assert.deepEqual(VATPart, estimate.allocations);
  }
  assert.deepEqual(parser.parse(nativeBid), parser.parse(readFileSync(fixturePath("browser.x84"), "utf8")));
  console.log("GAEB native and browser X83/X84 exchange and independent XML checks passed");
}
