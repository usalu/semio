import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { runNativeSiteComponentPublicationsV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/📋️plan/🟦️.ts";

type Call = { components: string[]; retainedSupport: boolean };
type Case = { id: string; components: string[]; pinned: boolean; expected: Call[] };
const cases: Case[] = JSON.parse(readFileSync(new URL("./site-component-publications.json", import.meta.url), "utf8"));

test("publication calls follow SQLite roster oracle and neutral fixture", async () => {
  const db = new Database(":memory:");
  db.run("CREATE TABLE roster (ordinal INTEGER, component TEXT)");
  for (const c of cases) {
    db.run("DELETE FROM roster");
    c.components.forEach((v, i) => db.run("INSERT INTO roster VALUES (?, ?)", [i, v]));
    const ordered = db.query("SELECT component FROM roster ORDER BY ordinal").all() as { component: string }[];
    const oracle = c.pinned
      ? ordered.map((v, i) => ({ components: [v.component], retainedSupport: i === ordered.length - 1 }))
      : [{ components: ordered.map(v => v.component), retainedSupport: true }];
    expect(c.expected).toEqual(oracle);
    const calls: Call[] = [];
    await runNativeSiteComponentPublicationsV1({ signal: new AbortController().signal, components: c.components, pinned: c.pinned, produce: async (components, retainedSupport) => { calls.push({ components: [...components], retainedSupport }); } });
    expect(calls).toEqual(oracle);
  }
  db.close();
});

test("empty roster rejects before effects", async () => {
  let effects = 0;
  await expect(runNativeSiteComponentPublicationsV1({ signal: new AbortController().signal, components: [], pinned: false, produce: async () => { effects++; } })).rejects.toThrow();
  expect(effects).toBe(0);
});

test("producer failure stops later publications", async () => {
  const calls: string[] = [];
  const failure = new Error("producer failed");
  await expect(runNativeSiteComponentPublicationsV1({ signal: new AbortController().signal, components: ["flow", "note", "graph"], pinned: true, produce: async components => { calls.push(components[0]); if (components[0] === "note") throw failure; } })).rejects.toBe(failure);
  expect(calls).toEqual(["flow", "note"]);
});

test("cancellation prevents effects before start and between publications", async () => {
  const before = new AbortController();
  before.abort();
  let effects = 0;
  await expect(runNativeSiteComponentPublicationsV1({ signal: before.signal, components: ["flow"], pinned: true, produce: async () => { effects++; } })).rejects.toThrow();
  expect(effects).toBe(0);
  const during = new AbortController();
  const calls: string[] = [];
  await expect(runNativeSiteComponentPublicationsV1({ signal: during.signal, components: ["flow", "note"], pinned: true, produce: async components => { calls.push(components[0]); during.abort(); } })).rejects.toThrow();
  expect(calls).toEqual(["flow"]);
});

test("pinned publications wait for each producer to settle", async () => {
  const events: string[] = [];
  let release!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  const work = runNativeSiteComponentPublicationsV1({ signal: new AbortController().signal, components: ["flow", "note"], pinned: true, produce: async components => {
    events.push(components[0]);
    if (components[0] === "flow") await gate;
  } });
  await Promise.resolve();
  expect(events).toEqual(["flow"]);
  release();
  await work;
  expect(events).toEqual(["flow", "note"]);
});
