import { expect, test } from "bun:test";
import { createSpawnedRefreshLedgerV1, spawnedGuestBodyKeyOfV1, spawnedPanelBodyKeyV1, treeWindowViewFieldsOfProgramV1 } from "../🟦️.ts";

const SPAWNED = ["stdio-office-3", "stdio-office-4"];
const ROW = "framework.history.commands␟framework.history.entry.1";
const resolver = spawnedGuestBodyKeyOfV1([{ id: "main", bodyKey: "main-body" }], ["framework.history"]);
const filed = (bodyKey: string) => ({ treeWindows: [{ bodyKey, nodeKey: ROW, open: true, offset: 0, rows: 2 }] });

/** 🪧️ The history row a person opened in a spawned program's History panel reaches that program's guest, under the guest's own body key. */
test("a spawned program's panel windows are addressed to that program only", () => {
  const request = filed(spawnedPanelBodyKeyV1("stdio-office-3", "framework.history"));
  expect(treeWindowViewFieldsOfProgramV1(request, "stdio-office-3", SPAWNED, resolver).treeWindows).toEqual([{ bodyKey: "framework.history", nodeKey: ROW, open: true, offset: 0, rows: 2 }]);
  expect(treeWindowViewFieldsOfProgramV1(request, "stdio-office-4", SPAWNED, resolver).treeWindows).toBeUndefined();
  expect(treeWindowViewFieldsOfProgramV1(request, null, SPAWNED, () => undefined).treeWindows).toBeUndefined();
});

/** 🧯️ The former defect: a plain panel body key is addressed to no spawned program at all, so the nested window stayed at length 0 of 2. */
test("a plain panel body key never reaches a spawned program", () => {
  for (const spawnedId of SPAWNED) expect(treeWindowViewFieldsOfProgramV1(filed("framework.history"), spawnedId, SPAWNED, resolver).treeWindows).toBeUndefined();
  expect(treeWindowViewFieldsOfProgramV1(filed("framework.history"), null, SPAWNED, () => undefined).treeWindows).toHaveLength(1);
});

test("a guest id resolves to its window body or its own panel body, nothing else", () => {
  expect([resolver("main"), resolver("framework.history"), resolver("framework.unknown")]).toEqual(["main-body", "framework.history", undefined]);
  expect([spawnedPanelBodyKeyV1(null, "framework.history"), spawnedPanelBodyKeyV1("stdio-office-3", "framework.history")]).toEqual(["framework.history", "stdio-office-3::framework.history"]);
});

/** 🧾️ A pass of the program just opened keeps its seed while a background program refreshes: one seed shared by both made the first pass publish nothing and the editor stay a skeleton. */
test("spawned refresh seeds and caches are kept per program", () => {
  const ledger = createSpawnedRefreshLedgerV1(() => new Map<string, string>());
  const background = ledger.enter("stdio-office-3", "editor:3");
  const opened = ledger.enter("stdio-office-4", "editor:4");
  expect(ledger.enter("stdio-office-3", "editor:3")).toBe(background);
  expect(opened).not.toBe(background);
  expect([ledger.current("stdio-office-4", "editor:4"), ledger.current("stdio-office-3", "editor:3")]).toEqual([true, true]);
  const replaced = ledger.enter("stdio-office-4", "editor:5");
  expect([replaced === opened, ledger.current("stdio-office-4", "editor:4"), ledger.current("stdio-office-4", "editor:5")]).toEqual([false, false, true]);
  ledger.retire(["stdio-office-4"]);
  expect([ledger.current("stdio-office-3", "editor:3"), ledger.current("stdio-office-4", "editor:5")]).toEqual([false, true]);
});
