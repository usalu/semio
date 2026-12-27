import { describe, expect, it } from "vitest";
import { runGroupSteps } from "./group-steps.ts";

describe("group steps", () => {
  it("stops without counting a refused reload", async () => {
    const calls: string[] = [];
    const result = await runGroupSteps(["a", "b", "c"], async id => { calls.push(id); return id === "b" ? "refused" : "loaded"; }, async () => {}, new AbortController().signal, () => {});
    expect(result).toEqual({ completed: 1, total: 3, outcome: "refused", pluginId: "b" });
    expect(calls).toEqual(["a", "b"]);
  });
  it("waits for in-flight work before retrying", async () => {
    let attempts = 0;
    let waits = 0;
    const result = await runGroupSteps(["a"], async () => ++attempts === 1 ? "in-flight" : "loaded", async () => { waits++; }, new AbortController().signal, () => {});
    expect(result).toEqual({ completed: 1, total: 1, outcome: "complete" });
    expect(waits).toBe(1);
  });
  it("does not count a cancelled reload", async () => {
    const abort = new AbortController();
    const result = await runGroupSteps(["a", "b"], async () => { abort.abort(); return "cancelled"; }, async () => {}, abort.signal, () => {});
    expect(result).toEqual({ completed: 0, total: 2, outcome: "cancelled", pluginId: "a" });
  });
  it("reports failed acquisition without continuing", async () => {
    const result = await runGroupSteps(["a", "b"], async () => "failed", async () => {}, new AbortController().signal, () => {});
    expect(result).toEqual({ completed: 0, total: 2, outcome: "failed", pluginId: "a" });
  });
  it("reports cancellation when an aborted install settles as failed", async () => {
    const abort = new AbortController();
    const result = await runGroupSteps(["a"], async () => { abort.abort(); return "failed"; }, async () => {}, abort.signal, () => {});
    expect(result).toEqual({ completed: 0, total: 1, outcome: "cancelled", pluginId: "a" });
  });
});
