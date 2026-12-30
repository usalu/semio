/** 🚧️ The supersede gate: nothing at risk passes, cancel and continue answer, saving must succeed. */
import { describe, expect, it } from "vitest";
import { synchronousPortFailures } from "./🧫️fixtures/🔣️.json";
import { SupersedeGateV1, type SupersedeChoiceV1, type SupersedeSaveV1 } from "../../🚧️supersede/🟦️.ts";

function run(choices: readonly SupersedeChoiceV1[], saves: readonly (SupersedeSaveV1 | "throw")[], risk: "content" | "none" | "unreadable" = "content") {
  const gate = new SupersedeGateV1(), failed: (string | null)[] = [], left = [...choices], results = [...saves];
  let saved = 0;
  gate.connect({ capture: () => ({
    name: "Plan", alive: () => true, current: () => true,
    atRisk: async () => { if (risk === "unreadable") throw new Error("history"); return risk === "content"; },
    save: async () => { saved += 1; const next = results.shift()!; if (next === "throw") throw new Error("disk"); return next; },
  }) });
  gate.subscribe(() => {
    const prompt = gate.current();
    if (prompt === null) return;
    failed.push(prompt.failed);
    queueMicrotask(() => prompt.answer(left.shift()!));
  });
  return gate.allow().then((allowed) => ({ allowed, saved, failed }));
}

describe("supersede gate", () => {
  it("asks nothing when nothing would be lost", async () => expect(await run([], [], "none")).toEqual({ allowed: true, saved: 0, failed: [] }));
  it("asks when the history cannot be read", async () => expect(await run(["cancel"], [], "unreadable")).toEqual({ allowed: false, saved: 0, failed: [null] }));
  it("keeps everything on cancel", async () => expect(await run(["cancel"], [])).toEqual({ allowed: false, saved: 0, failed: [null] }));
  it("goes on without saving when asked to", async () => expect(await run(["continue"], [])).toEqual({ allowed: true, saved: 0, failed: [null] }));
  it("goes on once saving succeeded", async () => expect(await run(["save"], ["saved"])).toEqual({ allowed: true, saved: 1, failed: [null] }));
  it("asks again when saving fails, and stays put on cancel", async () => expect(await run(["save", "save", "cancel"], ["failed", "throw"])).toEqual({ allowed: false, saved: 2, failed: [null, "failed", "failed"] }));
  it("says that the file would not open again and does not go on", async () => expect(await run(["save", "cancel"], ["too-large"])).toEqual({ allowed: false, saved: 1, failed: [null, "too-large"] }));
  for (const row of synchronousPortFailures) it(`keeps the document when the ${row.port} port throws synchronously`, async () => {
    const gate = new SupersedeGateV1();
    const seen: (string | null)[] = [];
    gate.connect({ capture: () => ({
      name: "Plan", alive: () => true, current: () => true,
      atRisk: () => { if (row.port === "document") throw new Error("history"); return Promise.resolve(true); },
      save: () => { throw new Error("archive"); },
    }) });
    gate.subscribe(() => {
      const prompt = gate.current();
      if (prompt === null) return;
      seen.push(prompt.failed);
      queueMicrotask(() => prompt.answer(row.port === "save" && seen.length === 1 ? "save" : "cancel"));
    });
    expect(await gate.allow()).toBe(false);
    expect(seen).toEqual(row.failures);
  });
  it("refuses a second request while the question is open", async () => {
    const gate = new SupersedeGateV1();
    gate.connect({ capture: () => ({ name: null, alive: () => true, current: () => true, atRisk: async () => true, save: async () => "saved" }) });
    const first = gate.allow();
    expect(await gate.allow()).toBe(false);
    while (gate.current() === null) await Promise.resolve();
    gate.current()!.answer("continue");
    expect(await first).toBe(true);
  });
});
