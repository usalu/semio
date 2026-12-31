import { expect, test } from "bun:test";
import { admitPreparedDocumentPortV1, createDocumentPortLeaseV1 } from "../🟦️.ts";

test("retirement during bind releases only that prepared port", async () => {
  const old = {}, successor = {};
  let slot: object | null = null, current = true, resume!: () => void;
  const gate = new Promise<void>(resolve => { resume = resolve; });
  const retired: object[] = []; let committed = false;
  const result = admitPreparedDocumentPortV1(() => current, async prepared => { prepared(old); await gate; }, port => { slot = port; }, async port => { retired.push(port); if (slot === port) slot = null; }, () => { committed = true; });
  await Promise.resolve();
  slot = successor; current = false; resume();
  await result;
  expect(retired).toEqual([old]);
  expect(slot).toBe(successor);
  expect(committed).toBe(false);
});

test("a port prepared after retirement is never installed", async () => {
  const port = {}; let current = true, resume!: () => void;
  const gate = new Promise<void>(resolve => { resume = resolve; });
  const calls: string[] = [];
  const result = admitPreparedDocumentPortV1(() => current, async prepared => { await gate; prepared(port); }, () => { calls.push("install"); }, async () => { calls.push("retire"); }, () => { calls.push("commit"); });
  current = false; resume(); await result;
  expect(calls).toEqual(["retire"]);
});

test("failed bind retires its prepared port and propagates failure", async () => {
  const port = {}; const calls: string[] = [];
  await expect(admitPreparedDocumentPortV1(() => true, async prepared => { prepared(port); throw Error("failed"); }, () => { calls.push("install"); }, async (_, failed) => { calls.push(failed ? "failed-retire" : "retire"); }, () => { calls.push("commit"); })).rejects.toThrow("failed");
  expect(calls).toEqual(["install", "failed-retire"]);
});

test("a provisional port finalizes only for its current owner and retires once", async () => {
  let current = true, commits = 0, retires = 0;
  const lease = createDocumentPortLeaseV1(() => current, () => { commits += 1; }, async () => { retires += 1; });
  current = false;
  expect(lease.commit()).toBe(false);
  expect(commits).toBe(0);
  await Promise.all([lease.retire(), lease.retire()]);
  expect(retires).toBe(1);
  current = true;
  expect(lease.commit()).toBe(false);
  const live = createDocumentPortLeaseV1(() => true, () => { commits += 1; }, async () => {});
  expect(live.commit()).toBe(true);
  expect(live.commit()).toBe(true);
  expect(commits).toBe(1);
});
