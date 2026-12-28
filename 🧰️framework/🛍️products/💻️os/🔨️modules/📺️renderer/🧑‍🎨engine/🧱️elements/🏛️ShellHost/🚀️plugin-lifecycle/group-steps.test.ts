import { describe, expect, it } from "vitest";
import { runGroupSteps } from "./group-steps.ts";

describe("group steps", () => {
  it("continues independent members without counting a refused reload", async () => {
    const calls: string[] = [];
    const result = await runGroupSteps(["a", "b", "c"], async id => { calls.push(id); return id === "b" ? "refused" : "loaded"; }, async () => {}, new AbortController().signal, () => {});
    expect(result).toEqual({ completed: 2, total: 3, outcome: "refused", pluginId: "b", blocked: ["b"] });
    expect(calls).toEqual(["a", "b", "c"]);
  });
  it("waits for in-flight work before retrying", async () => {
    let attempts = 0;
    let waits = 0;
    const result = await runGroupSteps(["a"], async () => ++attempts === 1 ? "in-flight" : "loaded", async () => { waits++; }, new AbortController().signal, () => {});
    expect(result).toEqual({ completed: 1, total: 1, outcome: "complete" });
    expect(waits).toBe(1);
  });
  it("runs an independent member while waiting on another branch", async () => {
    const calls: string[] = [];
    let active = true;
    const held = Promise.withResolvers<void>();
    const independent = Promise.withResolvers<void>();
    const operation = runGroupSteps(["a", "b", "c"], async id => {
      calls.push(id);
      if (id === "a" && active) return "in-flight";
      if (id === "c") independent.resolve();
      return "loaded";
    }, () => held.promise, new AbortController().signal, () => {}, new Map([["b", ["a"]]]));
    let timer: ReturnType<typeof setTimeout> | undefined;
    try {
      const deadline = new Promise<never>((_, reject) => { timer = setTimeout(() => reject(new Error("Independent operation remained queued")), 500); });
      await Promise.race([independent.promise, deadline]);
      expect(calls).toEqual(["a", "c"]);
    } finally { clearTimeout(timer); active = false; held.resolve(); }
    expect(await operation).toEqual({ completed: 3, total: 3, outcome: "complete" });
    expect(calls).toEqual(["a", "c", "a", "b"]);
  });
  it("does not count a cancelled reload", async () => {
    const abort = new AbortController();
    const result = await runGroupSteps(["a", "b"], async () => { abort.abort(); return "cancelled"; }, async () => {}, abort.signal, () => {});
    expect(result).toEqual({ completed: 0, total: 2, outcome: "cancelled", pluginId: "a" });
  });
  it("counts a committed member when cancellation arrives before its retirement settles", async () => {
    const abort = new AbortController(); const calls: string[] = [];
    const result = await runGroupSteps(["a", "b"], async id => { calls.push(id); abort.abort(); return "loaded"; }, async () => {}, abort.signal, () => {});
    expect(result).toEqual({ completed: 1, total: 2, outcome: "cancelled", pluginId: "a" });
    expect(calls).toEqual(["a"]);
  });
  it("reports a cleanup failure after counting the retired member", async () => {
    const result = await runGroupSteps(["a", "b"], async () => "failed-after-commit", async () => {}, new AbortController().signal, () => {});
    expect(result).toEqual({ completed: 2, total: 2, outcome: "failed", pluginId: "a" });
  });
  it("does not hide a cleanup failure after cancellation", async () => {
    const abort = new AbortController();
    const result = await runGroupSteps(["a"], async () => { abort.abort(); return "failed-after-commit"; }, async () => {}, abort.signal, () => {});
    expect(result).toEqual({ completed: 1, total: 1, outcome: "failed", pluginId: "a" });
  });
  it("skips a failed acquisition's dependents and continues independent members", async () => {
    const calls: string[] = [];
    const prerequisites = new Map([["b", ["a"]], ["c", ["b"]]]);
    const result = await runGroupSteps(["a", "b", "c", "d"], async id => { calls.push(id); return id === "a" ? "failed" : "loaded"; }, async () => {}, new AbortController().signal, () => {}, prerequisites);
    expect(result).toEqual({ completed: 1, total: 4, outcome: "failed", pluginId: "a", blocked: ["a", "b", "c"] });
    expect(calls).toEqual(["a", "d"]);
  });
  it("reports cancellation when an aborted install settles as failed", async () => {
    const abort = new AbortController();
    const result = await runGroupSteps(["a"], async () => { abort.abort(); return "failed"; }, async () => {}, abort.signal, () => {});
    expect(result).toEqual({ completed: 0, total: 1, outcome: "cancelled", pluginId: "a" });
  });
});
