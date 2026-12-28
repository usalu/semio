import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { settleForHandoverV1 } from "../../../🧭️session/🟦️.ts";

type Port = Omit<Parameters<typeof settleForHandoverV1>[0], "now" | "pause">;

const settle = async (port: Port) => {
  const started = Date.now();
  const outcome = settleForHandoverV1({ ...port, now: () => Date.now(), pause: (milliseconds) => new Promise((resolve) => setTimeout(resolve, milliseconds)) }).then((result) => ({ result, took: Date.now() - started }));
  await vi.runAllTimersAsync();
  return outcome;
};

describe("handing a document over", () => {
  beforeEach(() => { vi.useFakeTimers(); });
  afterEach(() => { vi.useRealTimers(); });
  it("waits until given input ran and nothing is unstored for half a second", async () => {
    let asked = 0;
    expect((await settle({ budget: 8_000, quiesce: async () => { asked++; }, unsaved: () => asked < 4 })).result).toBe("settled");
    expect(asked).toBe(8);
  });
  it("ends when the budget is used up if a given input never finishes", async () => {
    expect(await settle({ budget: 8_000, quiesce: () => new Promise(() => {}), unsaved: () => false })).toEqual({ result: "cut", took: 8_000 });
  });
  it("keeps the document when something is not stored in time", async () => {
    expect((await settle({ budget: 2_000, quiesce: async () => {}, unsaved: () => true })).result).toBe("unsaved");
  });
});
