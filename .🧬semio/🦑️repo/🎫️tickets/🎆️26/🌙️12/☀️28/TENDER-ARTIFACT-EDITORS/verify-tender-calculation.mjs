import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";

const fixture = new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/native-tender-calculation-cancellation.json", import.meta.url);
const input = JSON.parse(await readFile(fixture, "utf8"));
const db = new Database(":memory:");
const totals = db.query(`
  with recursive positions(n) as (
    select 1
    union all select n + 1 from positions where n < $positions
  ), basis as (
    select sum($unitPriceCents) as net from positions
  ), amounts as (
    select net, (net * $vatBasisPoints + 5000) / 10000 as tax from basis
  )
  select net as netCents, tax as taxCents, net + tax as grossCents from amounts
`).get({
  $positions: input.positions,
  $unitPriceCents: input.unitPriceCents,
  $vatBasisPoints: input.vatBasisPoints,
});
assert.deepEqual(totals, { netCents: input.netCents, taxCents: input.taxCents, grossCents: input.grossCents });
db.close();
console.log("Large native Tender calculation matched independent SQLite cents arithmetic");
