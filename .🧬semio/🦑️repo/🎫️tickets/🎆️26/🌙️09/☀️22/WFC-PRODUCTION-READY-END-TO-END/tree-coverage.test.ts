import { describe, expect, it } from "bun:test";
import { createTreeWindowSchedulerV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx";
describe("tree refresh coverage", () => {
 it("covers only the queued state included in a refresh", () => {
  const calls: string[] = [], timers: (() => void)[] = [];
  const s = createTreeWindowSchedulerV1({ refresh: key => calls.push(key), setTimer: f => (timers.push(f), f), clearTimer: () => {} });
  s.reportWindows("a", [{ nodeKey: "n", offset: 0, rows: 4 }], 4);
  const stamp = s.stamp();
  s.reportWindows("b", [{ nodeKey: "n", offset: 0, rows: 4 }], 4);
  s.markCovered(["a", "b"], stamp);
  timers.splice(0).forEach(f => f());
  expect(calls).toEqual(["b"]);
  s.settled("b");
  s.reportWindows("a", [{ nodeKey: "n", offset: 1, rows: 4 }], 4);
  const older = s.stamp();
  s.reportWindows("a", [{ nodeKey: "n", offset: 2, rows: 4 }], 4);
  s.markCovered(["a"], older);
  timers.splice(0).forEach(f => f());
  expect(calls).toEqual(["b", "a"]);
  expect(s.viewStateFields().treeWindows?.find(row => row.bodyKey === "a")?.offset).toBe(2);
 });
 it("retains deferred resource continuations covered by another refresh", async () => {
  const calls: string[] = [];
  const s = createTreeWindowSchedulerV1({ refresh: key => calls.push(key), setTimer: f => f, clearTimer: () => {} });
  const key = "framework.resource.v1.0000000000000001.0000000000000002.4";
  const release = s.deferResourceContinuations(["a"]);
  s.setFormPage("a", key, 1);
  await Promise.resolve();
  s.settled("a");
  s.setFormPage("a", key, 2);
  s.markCovered(["a"], s.stamp());
  release();
  expect(calls).toEqual(["a", "a"]);
  expect(s.viewStateFields().treeWindows?.[0]?.offset).toBe(2);
 });
 it("does not let a pre-reset stamp cover a new session", () => {
  const calls: string[] = [], timers: (() => void)[] = [];
  const s = createTreeWindowSchedulerV1({ refresh: key => calls.push(key), setTimer: f => (timers.push(f), f), clearTimer: () => {} });
  const old = s.stamp();
  s.reset();
  s.reportWindows("a", [{ nodeKey: "n", offset: 0, rows: 4 }], 4);
  s.markCovered(["a"], old);
  timers.splice(0).forEach(f => f());
  expect(calls).toEqual(["a"]);
 });
});
