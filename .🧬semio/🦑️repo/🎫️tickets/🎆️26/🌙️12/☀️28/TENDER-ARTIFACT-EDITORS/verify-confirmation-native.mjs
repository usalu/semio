import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { XMLParser } from "fast-xml-parser";

const tender = pathToFileURL(resolve("✏️s/🔌️plugins/📑️tender") + "/");
const { gaebOrders, readXml, writeXmlOrder } = await import(new URL("formats/xml.ts", tender));
const { document, fileDate, mixed, order } = JSON.parse(readFileSync(new URL("🧪️tests/gaeb-order.json", tender), "utf8"));
const out = new URL("🗑️generated/confirm-native/", import.meta.url);
const confirmation = { ...order, confirmation: true };
const single = { ...document, items: document.items.map(({ tax, ...row }) => row) };
const companion = structuredClone(document);
companion.date = "";
companion.client = companion.client.replaceAll(" ", "  ");
Object.assign(companion.items[0], { id: "original id", description: "Notes\n tail  ", quantity: 0.000001, price: 1e21 });
companion.items[3].quantity = 181703637716804.12;
companion.items[1].tax = document.tax;

const cases = { mixed: document, single, companion };
if (process.argv[2] === "prepare") {
  mkdirSync(out, { recursive: true });
  for (const [name, doc] of Object.entries(cases)) {
    const text = writeXmlOrder(doc, confirmation)
      .replace(/(<GAEBInfo>[\s\S]*?<Date>)\d{4}-\d{2}-\d{2}(?=<\/Date>)/u, (_, start) => start + fileDate);
    writeFileSync(new URL(name + ".x87", out), text);
  }
} else if (process.argv[2] === "verify") {
  const parser = new XMLParser({ ignoreAttributes: false, attributeNamePrefix: "", parseAttributeValue: false, parseTagValue: false });
  for (const [name, expected] of Object.entries(cases)) {
    const browser = readFileSync(new URL(name + ".x87", out), "utf8");
    const native = readFileSync(new URL("native-" + name + ".x87", out), "utf8");
    assert.equal(native, browser);
    const doc = readXml(native);
    assert.deepEqual(doc, expected);
    assert.deepEqual(gaebOrders.get(doc)?.order, confirmation);
    assert.equal(gaebOrders.get(doc)?.editable, true);
  }
  const native = readFileSync(new URL("native-mixed.x87", out), "utf8");
  const { GAEB: root } = parser.parse(native);
  assert.equal(root.xmlns, "http://www.gaeb.de/GAEB_DA_XML/DA87/3.4");
  assert.equal(root.GAEBInfo.Date, fileDate);
  assert.equal(root.Award.DP, "87");
  const { VATPart, ...totals } = root.Award.BoQ.BoQInfo.Totals;
  assert.deepEqual(totals, mixed.totals);
  assert.deepEqual(VATPart, mixed.allocations);
  console.log("GAEB X87 native and browser byte parity, metadata and independent XML totals verified");
} else {
  throw Error("Use prepare or verify");
}
