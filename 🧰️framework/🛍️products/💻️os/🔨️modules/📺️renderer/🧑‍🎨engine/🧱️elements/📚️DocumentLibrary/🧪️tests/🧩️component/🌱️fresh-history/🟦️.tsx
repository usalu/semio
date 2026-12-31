import { describe, expect, it } from "vitest";
import custody from "../../🧫️fixtures/fresh-history-custody.json";
import { freshHistoryV1 } from "../../../🧭️session/🟦️.ts";

describe("a fresh history", () => {
  it("keeps the shown state and its images as a new drawing and opens it", async () => {
    const calls: unknown[] = [];
    expect(await freshHistoryV1({
      current: () => true,
      discard: async () => {},
      fresh: async () => new Uint8Array([7]),
      references: async () => ["image"],
      keep: async (archive, references) => { calls.push(["keep", [...archive], references]); return "new"; },
      open: async (key) => { calls.push(["open", key]); },
    })).toBe("new");
    expect(calls).toEqual([["keep", [7], ["image"]], ["open", "new"]]);
  });
  it("keeps nothing when the state cannot be taken", async () => {
    const calls: unknown[] = [];
    await expect(freshHistoryV1({ current: () => true, discard: async () => {}, fresh: async () => { throw new Error("no"); }, references: async () => [], keep: async () => { calls.push("keep"); return "new"; }, open: async () => {} })).rejects.toThrow("no");
    expect(calls).toEqual([]);
  });
  for (const { retiredAt, opened, steps } of custody.cases) {
    it(`keeps the active document when the origin is retired at ${retiredAt ?? "no step"}`, async () => {
      let current = true;
      const observed: string[] = [], documents = new Set(["original"]);
      async function complete(step: string) {
        observed.push(step);
        await Promise.resolve();
        if (retiredAt === step) current = false;
      }
      const result = freshHistoryV1({
        current: () => current,
        fresh: async () => { await complete("capture"); return new Uint8Array([7]); },
        references: async () => { await complete("references"); return []; },
        keep: async () => { documents.add("new"); await complete("keep"); return "new"; },
        open: async (_key, assertCurrent) => { await complete("prepare-open"); assertCurrent(); observed.push("open"); },
        discard: async key => { observed.push("discard"); documents.delete(key); },
      });
      if (opened) await expect(result).resolves.toBe("new");
      else await expect(result).rejects.toThrow("fresh-history.source-retired");
      expect(observed).toEqual(steps);
      expect([...documents]).toEqual(opened ? ["original", "new"] : ["original"]);
    });
  }
});
