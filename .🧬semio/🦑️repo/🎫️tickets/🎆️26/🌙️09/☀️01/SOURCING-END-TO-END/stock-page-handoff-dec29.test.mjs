import { test, expect } from "bun:test";
import eq from "lodash/eq.js";
import rows from "./stock-page-handoff-dec29.json";
for (const row of rows) test(row.case, () => {
  const pair = { id: "beam" }; let input = { pair, bytes: Buffer.from(row.bytes, "hex") }; let target = null;
  const offered = row.same ? pair : structuredClone(pair);
  if (row.funded && eq(offered, input.pair)) { target = input; input = null; }
  expect(target !== null).toBe(row.transferred);
  const owner = target ?? input;
  expect(eq(owner.pair, pair)).toBe(true);
  expect(Buffer.from([...owner.bytes]).toString("hex")).toBe(row.bytes);
});
