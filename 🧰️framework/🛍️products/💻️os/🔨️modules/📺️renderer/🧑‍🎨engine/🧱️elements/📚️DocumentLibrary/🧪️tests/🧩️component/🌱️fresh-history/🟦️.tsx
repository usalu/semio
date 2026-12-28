import { describe, expect, it } from "vitest";
import { freshHistoryV1 } from "../../../🧭️session/🟦️.ts";

describe("a fresh history", () => {
  it("keeps the shown state and its images as a new drawing and opens it", async () => {
    const calls: unknown[] = [];
    expect(await freshHistoryV1({
      fresh: async () => new Uint8Array([7]),
      references: async () => ["image"],
      keep: async (archive, references) => { calls.push(["keep", [...archive], references]); return "new"; },
      open: async (key) => { calls.push(["open", key]); },
    })).toBe("new");
    expect(calls).toEqual([["keep", [7], ["image"]], ["open", "new"]]);
  });
  it("keeps nothing when the state cannot be taken", async () => {
    const calls: unknown[] = [];
    await expect(freshHistoryV1({ fresh: async () => { throw new Error("no"); }, references: async () => [], keep: async () => { calls.push("keep"); return "new"; }, open: async () => {} })).rejects.toThrow("no");
    expect(calls).toEqual([]);
  });
});
