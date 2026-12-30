import { test, expect } from "bun:test";
import eq from "lodash/eq.js";
import rows from "./stock-root-custody-dec29.json";
for (const row of rows) test(row.case, () => {
  const original = { reduction: 7, availability: 7 };
  let input = row.same ? original : structuredClone(original);
  let owned = null;
  if (row.funded && eq(input, original)) { owned = input; input = null; }
  expect(owned !== null).toBe(row.owned);
  expect(input !== null).toBe(row.retainedInput);
  if (owned) { expect(eq(owned, original)).toBe(true); owned = null; expect(owned).toBeNull(); }
});
