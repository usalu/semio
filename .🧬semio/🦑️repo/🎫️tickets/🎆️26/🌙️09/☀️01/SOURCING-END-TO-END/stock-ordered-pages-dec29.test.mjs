import { test, expect } from "bun:test";
import eq from "lodash/eq.js";
import rows from "./stock-ordered-pages-dec29.json";
for (const row of rows) test(row.case, () => {
  const pair = { reduction: 7, availability: 7 }, offered = row.same ? pair : structuredClone(pair);
  const first = Buffer.alloc(row.length, 42);
  const observed = first.subarray(0, row.read);
  expect(eq(pair, offered) && observed.length === first.length && row.funded).toBe(row.available);
});
