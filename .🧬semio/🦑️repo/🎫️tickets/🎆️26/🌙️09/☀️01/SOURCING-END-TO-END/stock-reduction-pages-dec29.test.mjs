import { test, expect } from "bun:test";
import flatten from "lodash/flatten.js";
import rows from "./stock-reduction-pages-dec29.json";
for (const row of rows) test(row.case, () => {
  const chunks = row.cancelAfter === null ? row.chunks : row.chunks.slice(0, row.cancelAfter);
  const bytes = flatten(chunks.map(chunk => [...Buffer.from(chunk, "hex")]));
  expect(Buffer.from(bytes).toString("hex")).toBe(row.expected);
});
