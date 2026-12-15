import { expect, test } from "bun:test";
import { graphHistoryObserved } from "./wfc-graph-history-witness.ts";

test("graph history must be visible and show exactly the expected edit count", () => {
  expect(graphHistoryObserved(true, true, 1, 1, [], ["Change Seed"])).toBe(true);
  expect(graphHistoryObserved(false, true, 1, 1, [], ["Change Seed"])).toBe(false);
  expect(graphHistoryObserved(true, false, 1, 1, [], ["Change Seed"])).toBe(false);
  expect(graphHistoryObserved(true, true, -1, null)).toBe(false);
  expect(graphHistoryObserved(true, true, 2, 1, [], ["Change Seed"])).toBe(false);
  expect(graphHistoryObserved(true, true, 0, null)).toBe(true);
  expect(graphHistoryObserved(true, true, 2, 2, ["Earlier"], ["New", "Earlier"])).toBe(true);
  expect(graphHistoryObserved(true, true, 2, 2, ["Earlier"], ["New", "Other"])).toBe(false);
  expect(graphHistoryObserved(true, true, 1, 1, [], [])).toBe(false);
});
