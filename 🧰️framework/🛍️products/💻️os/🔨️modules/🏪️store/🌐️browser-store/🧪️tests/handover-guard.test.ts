import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import type { BrowserLocksV1, BrowserStoreChannelV1 } from "../🟦️.ts";
import { createBrowserTabV1 } from "../🤝️handover/🟦️.ts";
import cases from "./handover-guard.json" with { type: "json" };

test("refuses unavailable locks but preserves an error thrown by the protected work", async () => {
  const channel: BrowserStoreChannelV1 = { postMessage() {}, addEventListener() {}, close() {} };
  const make = (locks: BrowserLocksV1) => createBrowserTabV1({ tab: "test", locks, channel, store: { claim: async () => 1 }, hooks: { handOver: async () => true, handedOver() {}, lost() {} } });
  const denied = { request: async () => { throw new DOMException("denied", "SecurityError"); } } as unknown as BrowserLocksV1;
  expect(await make(denied).protect("document", async () => {})).toBe("unavailable");
  const available = { request: async (name: string, _options: LockOptions, run: (lock: Lock) => Promise<unknown>) => run({ name, mode: "exclusive" }) } as unknown as BrowserLocksV1;
  const failure = new DOMException("work refused", "SecurityError");
  await expect(make(available).protect("document", async () => { throw failure; })).rejects.toBe(failure);
});

for (const row of cases) test("silent peer takeover of " + row.owner, async () => {
  const held = new Map<string, object>(); let steals = 0;
  const request = async <T>(name: string, options: LockOptions, run: (lock: Lock | null) => T | PromiseLike<T>): Promise<T> => {
    if (held.has(name) && !options.steal) return run(null);
    if (options.steal) steals++;
    const token = {}; held.set(name, token);
    try { return await run({ name, mode: "exclusive" }); }
    finally { if (held.get(name) === token) held.delete(name); }
  };
  const locks = { request, query: async () => ({}) } as BrowserLocksV1;
  const channel: BrowserStoreChannelV1 = { postMessage() {}, addEventListener() {}, close() {} };
  const make = (tab: string) => createBrowserTabV1({ tab, hearMs: 5, locks, channel, store: { claim: async () => 1 }, hooks: { handOver: async () => true, handedOver() {}, lost() {} } });
  const first = make("first"), second = make("second"), entered = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  const operation = row.owner === "mutation" ? first.protect("document", async () => { entered.resolve(); await finish.promise; }) : undefined;
  if (operation) await entered.promise; else expect((await first.claim("document")).role).toBe("editor");
  try {
    const result = await second.takeOver("document");
    using db = new Database(":memory:");
    const expected = db.query("select case when ? = 'mutation' then 'busy' else 'editor' end as role").get(row.owner) as { role: string };
    expect(expected.role).toBe(row.result);
    expect(result.role).toBe(row.result);
    expect(steals).toBe(row.steals);
  } finally { finish.resolve(); first.release("document"); second.release("document"); }
  if (operation) expect(await operation).toBe("done");
});

test("the shell resumes a declined owner without remounting its document", () => {
  const shell = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx", "utf8");
  const start = shell.indexOf("handoverCancelled: (id) =>");
  expect(start).toBeGreaterThan(-1);
  const handler = shell.slice(start, shell.indexOf(", lost }", start));
  expect(handler).toContain('state.activeId === id');
  expect(handler).toContain('state.handover === "giving"');
  expect(handler).toContain('drainedHandover = null');
  expect(handler).toContain('handover: undefined, cut: false');
  expect(handler).not.toContain('reopen(');
  expect(handler).not.toContain('abandonProgramContentV1');
  const save = shell.slice(shell.indexOf("async function handOver(id:"), shell.indexOf("function lost(id:"));
  expect(save).toContain('state.handover !== "giving" || active !== leaving || state.activeId !== id');
});
