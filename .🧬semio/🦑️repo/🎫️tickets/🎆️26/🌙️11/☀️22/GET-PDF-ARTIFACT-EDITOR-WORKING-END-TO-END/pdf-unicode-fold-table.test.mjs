import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { caseFolder, encodeCaseFoldSource } from "./pdf-unicode-fold-table.mjs";

const source = await readFile(new URL("./🗑️generated/CaseFolding-16.0.0.txt", import.meta.url));
const controls = JSON.parse(await readFile(new URL("./pdf-unicode-fold-cases.json", import.meta.url), "utf8"));

test("the pinned table folds without case-tailoring", () => {
  const { table, receipt } = encodeCaseFoldSource(source);
  const fold = caseFolder(table);
  assert.equal(receipt.tableBytes, 12 + receipt.rowBytes * receipt.rows);
  for (const [actual, expected] of controls) assert.equal(fold(actual), expected);
  table.fill(0);
  assert.equal(fold("Maße"), "masse");
});

test("unauthorized source bytes and malformed runtime tables are refused", () => {
  assert.throws(() => encodeCaseFoldSource(Buffer.from("invalid source")), /digest/u);
  const { table } = encodeCaseFoldSource(source);
  for (const [at, value, reason] of [[0, 0, /header/u], [8, 0, /extent/u], [12, 0x110000, /mapping/u], [16, 0, /mapping/u], [20, 0xd800, /mapping/u], [24, 0x61, /mapping/u]]) {
    const changed = Buffer.from(table);
    changed.writeUInt32BE(value, at);
    assert.throws(() => caseFolder(changed), reason);
  }
  assert.throws(() => caseFolder(table.subarray(0, -1)), /extent/u);
});
