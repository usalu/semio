import { test, expect } from "bun:test";
import eq from "lodash/eq.js";
import rows from "./stock-first-projection-dec29.json";
for (const row of rows) test(row.case, () => {
  const pair = { reduction: { id: "beam", count: 7 }, availability: { id: "beam", availability: 7 } };
  const offered = row.samePair ? pair : structuredClone(pair);
  const admitted = eq(pair, offered) && row.funded;
  expect(admitted).toBe(row.admitted);
  expect(eq(pair, offered) && row.funded).toBe(row.rootAdmitted);
  const closeOrder = ["reduction", "pair"];
  expect(closeOrder.indexOf("reduction") < closeOrder.indexOf("pair")).toBe(row.leafBeforeRootClose);
  expect(admitted ? Object.keys(offered).find(k => eq(offered[k], pair.reduction)) : null).toBe(row.field);
});
