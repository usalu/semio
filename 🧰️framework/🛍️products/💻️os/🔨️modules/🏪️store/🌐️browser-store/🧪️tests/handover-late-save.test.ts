import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import type { BrowserLocksV1, BrowserStoreChannelV1 } from "../🟦️.ts";
import { createBrowserTabV1 } from "../🤝️handover/🟦️.ts";
import fixture from "./handover-late-save.json" with { type: "json" };

test("a save finishing after takeover times out keeps the original writer", async () => {
  const held = new Map<string, object>();
  const request = async <T>(name: string, options: LockOptions, run: (lock: Lock | null) => T | PromiseLike<T>): Promise<T> => {
    if (held.has(name) && !options.steal) return run(null);
    const token = {}; held.set(name, token);
    try { return await run({ name, mode: "exclusive" }); }
    finally { if (held.get(name) === token) held.delete(name); }
  };
  const locks = { request, query: async () => ({}) } as BrowserLocksV1;
  const listeners = new Set<(event: { data: unknown }) => void>();
  const channel = (): BrowserStoreChannelV1 => {
    let own: ((event: { data: unknown }) => void) | undefined;
    return { addEventListener: (_, listener) => { own = listener; listeners.add(listener); }, postMessage: data => { for (const listener of listeners) if (listener !== own) queueMicrotask(() => listener({ data })); }, close: () => { if (own) listeners.delete(own); } };
  };
  const saving = Promise.withResolvers<boolean>(), started = Promise.withResolvers<void>();
  let handed = 0, cancelled = 0;
  const owner = createBrowserTabV1({ tab: "owner", locks, channel: channel(), store: { claim: async () => 1 }, hooks: { handOver: async () => { started.resolve(); return saving.promise; }, handedOver: () => { handed++; }, handoverCancelled: () => { cancelled++; }, lost() {} } });
  const observer = createBrowserTabV1({ tab: "requester", locks, channel: channel(), finishMs: fixture.finishMs, hearMs: 1000, store: { claim: async () => 2 }, hooks: { handOver: async () => true, handedOver() {}, lost() {} } });
  try {
    expect((await owner.claim(fixture.document)).role).toBe(fixture.owner);
    const pending = observer.takeOver(fixture.document);
    await started.promise;
    expect((await pending).role).toBe(fixture.requester);
    await new Promise(resolve => setTimeout(resolve, 0));
    expect(cancelled).toBe(1);
    expect(owner.epoch(fixture.document)).toBe(1);
    expect(await observer.protect(fixture.document, async () => { throw Error("unexpected mutation"); })).toBe("busy");
    expect((await observer.claim(fixture.document)).role).toBe("viewer");
    saving.resolve(true);
    await new Promise(resolve => setTimeout(resolve, 0));
    using db = new Database(":memory:");
    const expected = db.query("select 'editor' as owner, 'viewer' as observer, 0 as handed").get() as { owner: string; observer: string; handed: number };
    expect(expected).toEqual({ owner: fixture.owner, observer: fixture.observer, handed: fixture.handed });
    expect(owner.epoch(fixture.document)).toBe(1);
    expect((await observer.claim(fixture.document)).role).toBe(expected.observer);
    expect(handed).toBe(expected.handed);
    expect(cancelled).toBe(1);
  } finally { saving.resolve(false); owner.release(fixture.document); observer.release(fixture.document); }
});
