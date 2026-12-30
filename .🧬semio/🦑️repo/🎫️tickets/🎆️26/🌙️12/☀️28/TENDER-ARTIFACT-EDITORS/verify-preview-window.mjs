import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Decimal from "decimal.js";

const fixtures = new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/", import.meta.url);
const read = async name => JSON.parse(await readFile(new URL(name, fixtures), "utf8"));
const [fixture, { document }] = await Promise.all([read("native-preview-window.json"), read("cases.json")]);
const round = value => value.toDecimalPlaces(2, Decimal.ROUND_HALF_UP);
const item = document.items[1];
const net = round(new Decimal(item.quantity).times(item.price)).times(fixture.positionCount);
const vat = round(net.times(document.tax).div(100));
assert.equal(fixture.grossLabel, `Total ${document.currency} ${net.plus(vat).toFixed(2)}`);
const positionPageStarts = Array.from({ length: fixture.positionCount }, (_, index) => index).filter(index => index % 16 === 0);
assert.deepEqual(fixture.positionStarts, positionPageStarts);
assert.equal(fixture.pageCount, positionPageStarts.length + 1);
console.log("Native preview fixture matches Decimal.js totals and ordinal pagination");
