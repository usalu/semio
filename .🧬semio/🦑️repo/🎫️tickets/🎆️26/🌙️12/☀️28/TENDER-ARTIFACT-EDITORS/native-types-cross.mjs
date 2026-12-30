// Usage: node native-types-cross.mjs <directory with gaeb/ and onorm/ native outputs>
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import assert from "node:assert/strict";

const plugin = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📑️tender";
const load = (path) => import(pathToFileURL(join(plugin, path)).href);
const out = process.argv[2];
const { writeXml, writeXmlOrder, writeGaebBid, writeGaebAlternative, writeOnormBid, readXml, mergePrices } = await load("formats/xml.ts");
const { verifyBid } = await load("bid-exchange.ts");
const options = JSON.parse(readFileSync(join(plugin, "🧪️tests/options.json"), "utf8"));
const doc = options.document;
const unpriced = { ...doc, tax: 0, items: doc.items.map((row) => ({ ...row, price: 0 })) };
const bidder = { name: "Boden AG", street: "Weg 1", postalCode: "8000", city: "Zürich" };
const address = (name) => ({ name, street: "Weg 1", postalCode: "8000", city: "Zürich" });
const order = { number: "A-1", date: "2026-12-28", owner: address("Stadt"), contractor: address("Boden AG") };
const gaeb = {
  x80: writeXml(doc, "gaeb", "80"), x81: writeXml(doc, "gaeb", "81"), x82: writeXml(doc, "gaeb", "82"),
  x83: writeXml(unpriced, "gaeb", "83"), x84: writeGaebBid(doc, bidder), x85: writeGaebAlternative(doc, bidder, "2026-12-28"),
  x86: writeXmlOrder(doc, order), x87: writeXmlOrder(doc, { ...order, confirmation: true }),
};
const onorm = { estimate: writeXml(doc, "onorm"), request: writeXml(unpriced, "onormRequest"), bid: writeOnormBid(doc, { name: "Boden AG" }, "2026-12-28") };
for (const [phase, text] of Object.entries(gaeb)) writeFileSync(join(out, "gaeb", "browser." + phase), text);
for (const [phase, text] of Object.entries(onorm)) writeFileSync(join(out, "onorm", `browser-${phase}.onlv`), text);

const fields = (value) => value.items.map(({ kind, code, title, description, unit, quantity, price, provisional, group, variant }) =>
  JSON.parse(JSON.stringify({ kind, code, title, description, unit, quantity, price, provisional, group, variant })));
let failed = 0;
const check = (label, action) => {
  try {
    action();
    console.log("ok", label);
  } catch (error) {
    failed++;
    console.log("FAIL", label, String(error.message).split("\n").slice(0, 12).join("\n"));
  }
};
for (const phase of Object.keys(gaeb)) {
  const text = readFileSync(join(out, "gaeb", "native." + phase), "utf8");
  check("GAEB native " + phase, () => {
    const read = phase === "x84" ? mergePrices(readXml(gaeb.x83), readXml(text)) : readXml(text);
    assert.deepEqual(fields(read), fields(phase === "x83" ? unpriced : doc));
    assert.equal(read.commercial, undefined);
  });
}
for (const phase of ["estimate", "request"]) {
  const text = readFileSync(join(out, "onorm", `native-${phase}.onlv`), "utf8");
  check("ONLV native " + phase, () => {
    const read = readXml(text);
    assert.deepEqual(fields(read), fields(phase === "request" ? unpriced : doc));
    assert.equal(read.commercial, undefined);
  });
}
const bytes = readFileSync(join(out, "onorm", "native-bid.onlv"));
const offer = await verifyBid(readXml(onorm.request), { name: "native-bid.onlv", bytes }).catch((error) => error);
check("ONLV native bid merge", () => {
  assert.ok(offer.doc, offer.message);
  assert.deepEqual(fields(offer.doc), fields(doc));
  assert.equal(offer.netCents, 105000);
});
const { encode, decode } = await load("exchange.ts");
const { prepareSiaBid } = await load("formats/sia-offer.ts");
const swiss = { ...doc, currency: "CHF" };
const zeroed = { ...swiss, items: swiss.items.map((row) => ({ ...row, price: 0 })) };
const sia = {
  "document.crbx": await encode(swiss, "sia"), "document.sia.zip": await encode(swiss, "siaSet"),
  "bid.crbx": await prepareSiaBid(swiss, "crbx"), "bid.e1s": await prepareSiaBid(swiss, "e1s"), "bid.sia.zip": await prepareSiaBid(swiss, "sia.zip"),
};
for (const [name, bytes] of Object.entries(sia)) writeFileSync(join(out, "sia", "browser-" + name), bytes);
for (const name of Object.keys(sia)) {
  const bytes = readFileSync(join(out, "sia", "native-" + name));
  const bid = name.startsWith("bid");
  const result = await (bid ? verifyBid(zeroed, { name, bytes }).then((offer) => offer.doc) : decode(bytes, name).then(([value]) => value)).catch((error) => error);
  check("SIA native " + name, () => {
    assert.ok(result.items, result.message);
    assert.deepEqual(fields(result), fields(swiss));
  });
}
process.exitCode = failed ? 1 : 0;
