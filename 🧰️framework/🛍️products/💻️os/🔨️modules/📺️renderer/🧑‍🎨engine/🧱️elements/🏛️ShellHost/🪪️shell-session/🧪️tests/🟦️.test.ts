/** 🧪️ Edit, keep, reopen, undo: the author a reopened shell claims still owns the kept edits. A kept edit is undone by the store's rule, the newest one whose author is the opened actor. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020";
import { shellActorId } from "../../🔐️identity-binding/🟦️.ts";
import { openShellSessionV1, type ShellSessionStorePortV1 } from "../🟦️.ts";
import corpus from "../🧫️fixtures/🔣️.json";

type Step = { open?: string; actor?: string; in?: string; copiedFrom?: string; close?: string; add?: string; undo?: string; walls?: string[] };

const store = (values = new Map<string, string>()): ShellSessionStorePortV1 & { values: Map<string, string> } => ({ values, get: (key) => values.get(key) ?? null, set: (key, value) => void values.set(key, value) });

describe("shell session", () => {
  test("the fixture matches its schema", () => {
    expect(new Ajv2020().compile(JSON.parse(readFileSync(new URL("../🧬️schema/🔣️.json", import.meta.url), "utf8")))(corpus)).toBe(true);
  });

  for (const row of corpus.cases) test(row.name, async () => {
    const device = store(), tabs = new Map<string, ReturnType<typeof store>>(), held = new Map<string, string>(), actors = new Map<string, string>(), labels = new Map<string, string>();
    let kept: { wall: string; actor: string | null }[] = [{ wall: "Wall 1", actor: null }], minted = 0;
    for (const step of row.steps as Step[]) {
      if (step.open !== undefined) {
        const name = step.open;
        const tab = tabs.get(name) ?? store(new Map(step.copiedFrom === undefined ? [] : tabs.get(step.copiedFrom)!.values));
        tabs.set(name, tab);
        for (const [id, holder] of held) if (holder === name) held.delete(id);
        const claim = row.locks === false ? null : async (id: string) => (row.locks === "silent" ? new Promise<boolean>(() => {}) : row.locks === "refused" ? Promise.reject(new Error("refused")) : held.has(id) ? false : (held.set(id, name), true));
        const sessionId = await openShellSessionV1({ device, tab, claim, mint: () => `s${++minted}`, deadlineMs: 20 }).claimed;
        actors.set(name, shellActorId(sessionId, row.user === undefined ? null : ({ userId: row.user } as never)));
        const actor = actors.get(name)!;
        expect([...actors].filter(([other, value]) => other !== name && value === actor)).toEqual([]);
        if (!labels.has(step.actor!)) expect([...labels.values()]).not.toContain(actor);
        expect(actor).toBe(labels.get(step.actor!) ?? actor);
        labels.set(step.actor!, actor);
      } else if (step.close !== undefined) {
        actors.delete(step.close);
        for (const [id, holder] of held) if (holder === step.close) held.delete(id);
      } else if (step.add !== undefined) {
        kept = [...kept, { wall: step.add, actor: actors.get(step.in!)! }];
      } else {
        const own = kept.map((edit) => edit.actor).lastIndexOf(actors.get(step.undo!)!);
        kept = kept.filter((_, index) => index !== own || own < 0);
        expect(kept.map((edit) => edit.wall)).toEqual(step.walls!);
      }
    }
  });
});
