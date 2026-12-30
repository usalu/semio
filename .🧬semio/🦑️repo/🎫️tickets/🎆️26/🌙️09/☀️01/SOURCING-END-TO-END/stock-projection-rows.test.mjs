import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import test from "node:test";
import { csvParseRows } from "d3-dsv";
const cases = JSON.parse(readFileSync(new URL("./stock-projection-rows.json", import.meta.url), "utf8")).cases;
for (const row of cases) test(`stock retained row fixture: ${row.text}`, () => {
  assert.deepEqual(csvParseRows(row.text).map(record => record.length), row.widths);
  const bytes = new TextEncoder().encode(row.text), utf8 = new TextDecoder("utf-8", { fatal: true });
  let decoded = "";
  for (const byte of bytes) decoded += utf8.decode(Uint8Array.of(byte), { stream: true });
  decoded += utf8.decode();
  assert.equal(decoded, row.text);
});
