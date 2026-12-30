import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [repo, output] = process.argv.slice(2);
assert.ok(repo && output, "Pass the repository and generated output directories");
const formats = resolve(repo, "✏️s/🔌️plugins/📑️tender/formats");
const tests = resolve(formats, "tests");
const readJson = async (path) => JSON.parse(await readFile(path, "utf8"));
const require = createRequire(resolve(tests, "onorm-bid-vat.test.mjs"));
const Decimal = require("decimal.js");
const { XMLParser } = require("fast-xml-parser");
const { applyOnormBid, readOnormBid } = await import(pathToFileURL(resolve(formats, "onorm-bid.ts")));
const { readXmlDocument } = await import(pathToFileURL(resolve(formats, "xml.ts")));
const mixed = (await readJson(resolve(tests, "onorm-vat.json"))).document;
const uniform = { ...mixed, items: mixed.items.map((row) => row.kind === "item" ? { ...row, tax: 13 } : row) };
const parser = new XMLParser({ ignoreAttributes: false, parseTagValue: false });
const dollars = (amount) => amount.toDecimalPlaces(2, Decimal.ROUND_HALF_UP);
const array = (value) => Array.isArray(value) ? value : value ? [value] : [];

for (const [file, document, date] of [
  ["neutral-bid", await readJson(resolve(tests, "tender.json")), "2026-03-16"],
  ["grouped-bid", await readJson(resolve(tests, "nested-tender.json")), "2026-03-16"],
  ["mixed-bid", mixed, "2026-10-13"],
  ["single-override-bid", uniform, "2026-10-13"],
]) {
  const request = { ...document, items: document.items.map((row) => ({ ...row, price: 0 })) };
  const bytes = await readFile(resolve(output, "rust-" + file + ".onlv"));
  const xml = bytes.toString("utf8");
  const offer = readOnormBid(bytes);
  assert.equal(offer.bidder, "Nord Glas GmbH", file);
  assert.equal(offer.bidderNumber, 7, file);
  assert.equal(offer.date, date, file);
  assert.deepEqual(applyOnormBid(request, offer), document, file);
  assert.deepEqual(readXmlDocument(xml), [document, "onormBid"], file);

  const native = parser.parse(xml).onlv["angebots-lv"];
  const positions = native["gliederung-posfrei"]
    ? array(native["gliederung-posfrei"].positionen.position).map((child) => child["pos-eigenschaften"])
    : array(native["gliederung-lg"]["lg-liste"].lg).flatMap((group) =>
        array(group["ulg-liste"].ulg).flatMap((subgroup) =>
          array(subgroup.positionen.grundtextnr).map((record) => record.ungeteilteposition["pos-eigenschaften"])));
  const byRate = new Map();
  for (const position of positions.filter((position) => position.preis)) {
    const net = dollars(new Decimal(position.lvmenge).times(position.preis.gesamt));
    assert.equal(net.toFixed(2), position.pospreis, file);
    const code = position.ustkennzeichen ?? "";
    byRate.set(code, (byRate.get(code) ?? new Decimal(0)).plus(net));
  }
  const summary = native.summenormalausfuehrung;
  const allocations = summary.ust ? [summary.ust] : array(summary.ustanteile.ustanteil);
  assert.equal(allocations.length, byRate.size, file);
  let billNet = new Decimal(0);
  let billTax = new Decimal(0);
  for (const allocation of allocations) {
    const net = byRate.get(allocation["@_ustkennzeichen"] ?? "");
    const tax = dollars(net.times(allocation.ustsatz).div(100));
    assert.equal(tax.toFixed(2), allocation.ustbetrag, file);
    if (!summary.ust) {
      assert.equal(net.toFixed(2), allocation.netto, file);
      assert.equal(net.plus(tax).toFixed(2), allocation.brutto, file);
    }
    billNet = billNet.plus(net);
    billTax = billTax.plus(tax);
  }
  assert.equal(billNet.toFixed(2), summary["summe-des-lv"], file);
  assert.equal(billNet.toFixed(2), summary.gesamtpreis, file);
  assert.equal(billNet.plus(billTax).toFixed(2), summary.angebotspreis, file);
  console.log(file + " verified in the browser implementation and with independent XML and decimal libraries");
}
