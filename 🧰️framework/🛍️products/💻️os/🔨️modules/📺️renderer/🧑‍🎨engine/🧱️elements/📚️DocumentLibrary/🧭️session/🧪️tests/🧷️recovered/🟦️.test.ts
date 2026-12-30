/** 🧷️ A drawing kept apart is stored with its byte files or not at all. */
import { describe, expect, test } from "bun:test";
import { keepUnmergedV1, storeRecoveredV1 } from "../../🟦️.ts";

describe("a recovered drawing", () => {
  const port = (calls: string[], outcome: Readonly<{ current?: boolean; written?: boolean }> = {}) => ({
    create: async () => { calls.push("create"); return "copy"; },
    references: async (key: string) => { calls.push(`references ${key}`); return ["image"]; },
    current: () => outcome.current ?? true,
    write: async (key: string, references: readonly string[]) => { calls.push(`write ${key} ${references}`); return outcome.written === false ? { ok: false as const, reason: "quota" } : { ok: true as const }; },
    discard: async (key: string) => { calls.push(`discard ${key}`); },
  });
  test("is stored with the byte files it names", async () => {
    const calls: string[] = [];
    await storeRecoveredV1(port(calls));
    expect(calls).toEqual(["create", "references copy", "write copy image"]);
  });
  test("leaves no drawing behind when the program was retired or the write is refused", async () => {
    const retired: string[] = [], refused: string[] = [];
    await expect(storeRecoveredV1(port(retired, { current: false }))).rejects.toThrow("program-retired");
    await expect(storeRecoveredV1(port(refused, { written: false }))).rejects.toThrow("not-stored: quota");
    expect(retired).toEqual(["create", "references copy", "discard copy"]);
    expect(refused).toEqual(["create", "references copy", "write copy image", "discard copy"]);
  });
});

describe("keeping a drawing apart before a load", () => {
  const run = (calls: string[], stop: Readonly<{ during: "quiesce" | "program"; by: "signal" | "owner" }>) => {
    const abort = new AbortController();
    let held = true;
    const give = () => { if (stop.by === "signal") abort.abort(); else held = false; };
    return keepUnmergedV1({
      stored: new Uint8Array([1]), patience: 60_000, last: {}, signal: abort.signal, current: () => held,
      cover: () => { calls.push("cover"); return () => calls.push("uncover"); },
      quiesce: () => { if (stop.during !== "quiesce") return Promise.resolve(); queueMicrotask(give); return stop.by === "signal" ? new Promise(() => {}) : Promise.resolve(); },
      program: async () => { calls.push("program"); if (stop.during === "program") give(); return new Uint8Array([2]); },
      keep: async () => { calls.push("keep"); return "copy"; },
      told: () => calls.push("told"),
      failed: () => calls.push("failed"),
    });
  };
  for (const by of ["signal", "owner"] as const) {
    test(`stops without a word when the ${by} cancels while input is waited for`, async () => {
      const calls: string[] = [];
      expect(await run(calls, { during: "quiesce", by })).toBeNull();
      expect(calls).toEqual(["cover", "uncover"]);
    });
    test(`keeps nothing when the ${by} cancels while the program is read`, async () => {
      const calls: string[] = [];
      expect(await run(calls, { during: "program", by })).toBeNull();
      expect(calls).toEqual(["cover", "program", "uncover"]);
    });
  }
});
