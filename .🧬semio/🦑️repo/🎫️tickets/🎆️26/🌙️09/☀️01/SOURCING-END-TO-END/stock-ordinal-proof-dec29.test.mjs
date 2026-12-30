import { test, expect } from "bun:test";
import eq from "lodash/eq.js";
import cases from "./stock-ordinal-proof-dec29.json";
for (const row of cases) test(row.case, () => {
  const original = {}, foreign = {}, authored = {}, other = {};
  const sources = { original, foreign }, specs = { authored, foreign: other };
  const accepted = row.complete && row.open && eq(sources[row.source], original) && eq(sources[row.body], original) && row.tag === 2 && eq(specs[row.spec], authored);
  expect(accepted).toBe(row.expected);
});
