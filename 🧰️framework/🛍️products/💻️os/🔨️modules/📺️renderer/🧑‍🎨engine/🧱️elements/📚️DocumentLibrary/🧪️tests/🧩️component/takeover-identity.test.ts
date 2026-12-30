import { expect, it, vi } from "vitest";
import { DatabaseSync } from "node:sqlite";
import { createBrowserDocumentWritersV1 } from "../../🗄️browser-documents/🟦️.ts";
import { takeOverSelectedDocumentV1 } from "../../🪝️shell/🤝️takeover/🟦️.ts";
import { createBrowserTabV1, type BrowserTabV1 } from "../../../../../../🏪️store/🌐️browser-store/🤝️handover/🟦️.ts";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { browserLibraryV1 } from "../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import cases from "../🧫️fixtures/takeover-identity.json";
import reopenFailures from "../🧫️fixtures/takeover-reopen-failure.json";
import takeoverRefusal from "../🧫️fixtures/takeover-refusal.json";
it.each(cases)("fences $name", async ({ selected, outcome, bound, reopened, released, busy }) => {
  let current = "a", epoch: number | undefined;
  const pending = Promise.withResolvers<{ role: "editor"; epoch: number } | { role: "busy" }>();
  const tab = { takeOver: vi.fn(() => pending.promise), epoch: () => epoch, release: vi.fn(() => { epoch = undefined; }), claim: async () => ({ role: "editor" as const, epoch: 5 }) } as unknown as BrowserTabV1;
  const writers = createBrowserDocumentWritersV1(async () => tab);
  const reopen = vi.fn(async () => true), onBusy = vi.fn(), failed = vi.fn();
  const operation = takeOverSelectedDocumentV1({ current: () => current, tab: async () => tab, releaseUnused: (owner, id, claimed) => writers.releaseIfUnused(owner, id, claimed), reopen, busy: onBusy, failed });
  await vi.waitFor(() => expect(tab.takeOver).toHaveBeenCalledTimes(1));
  current = selected;
  if (outcome === "editor") epoch = 5;
  if (bound) await writers.open("a", { handle: {}, instanceId: 1 }, new AbortController().signal, async () => ({}));
  pending.resolve(outcome === "editor" ? { role: "editor", epoch: 5 } : { role: "busy" });
  await operation;
  using db = new DatabaseSync(":memory:");
  const oracle = db.prepare("select ? = 'a' and ? = 'editor' as reopened, ? <> 'a' and ? = 'editor' and not ? as released, ? = 'a' and ? <> 'editor' as busy").get(selected, outcome, selected, outcome, Number(bound), selected, outcome) as { reopened:number;released:number;busy:number };
  expect([oracle.reopened, oracle.released, oracle.busy]).toEqual([reopened,released,busy]);
  expect(reopen).toHaveBeenCalledTimes(reopened);expect(tab.release).toHaveBeenCalledTimes(released);expect(onBusy).toHaveBeenCalledTimes(busy);expect(failed).not.toHaveBeenCalled();
});

it("releases an unused claim if the selection changes during reopen preparation", async () => {
  let current = "a", epoch: number | undefined;
  const entered = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  const tab = { takeOver: async () => { epoch = 5; return { role: "editor" as const, epoch: 5 }; }, epoch: () => epoch, release: vi.fn(() => { epoch = undefined; }), claim: async () => ({ role: "editor" as const, epoch: 5 }) } as unknown as BrowserTabV1;
  const writers = createBrowserDocumentWritersV1(async () => tab), opened = vi.fn(), failed = vi.fn();
  const reopen = async (_id: string, stillCurrent: () => boolean) => { entered.resolve(); await finish.promise; if (!stillCurrent()) return false; opened(); return true; };
  const operation = takeOverSelectedDocumentV1({ current: () => current, tab: async () => tab, releaseUnused: (owner, id, claimed) => writers.releaseIfUnused(owner, id, claimed), reopen, busy: vi.fn(), failed });
  await entered.promise; current = "b"; finish.resolve(); await operation;
  expect(opened).not.toHaveBeenCalled(); expect(tab.release).toHaveBeenCalledTimes(1); expect(failed).not.toHaveBeenCalled();
});

it("releases an unused claim if reopen preparation fails after a switch", async () => {
  let current = "a", epoch: number | undefined;
  const entered = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  const tab = { takeOver: async () => { epoch = 5; return { role: "editor" as const, epoch: 5 }; }, epoch: () => epoch, release: vi.fn(() => { epoch = undefined; }), claim: async () => ({ role: "editor" as const, epoch: 5 }) } as unknown as BrowserTabV1;
  const writers = createBrowserDocumentWritersV1(async () => tab), failed = vi.fn();
  const operation = takeOverSelectedDocumentV1({ current: () => current, tab: async () => tab, releaseUnused: (owner, id, claimed) => writers.releaseIfUnused(owner, id, claimed), reopen: async () => { entered.resolve(); await finish.promise; throw new Error("open refused"); }, busy: vi.fn(), failed });
  await entered.promise; current = "b"; finish.resolve(); await operation;
  expect(tab.release).toHaveBeenCalledTimes(1); expect(failed).toHaveBeenCalledTimes(1);
});

it("does not start takeover when the selection changes while the tab opens", async () => {
  let current = "a";
  const pending = Promise.withResolvers<BrowserTabV1>(), takeover = vi.fn();
  const reopen = vi.fn(async () => true), busy = vi.fn(), failed = vi.fn(), releaseUnused = vi.fn(async () => {});
  const operation = takeOverSelectedDocumentV1({ current: () => current, tab: () => pending.promise, releaseUnused, reopen, busy, failed });
  current = "b"; pending.resolve({ takeOver: takeover } as unknown as BrowserTabV1); await operation;
  expect(takeover).not.toHaveBeenCalled(); expect(reopen).not.toHaveBeenCalled(); expect(busy).not.toHaveBeenCalled(); expect(releaseUnused).not.toHaveBeenCalled(); expect(failed).not.toHaveBeenCalled();
});

it.each(reopenFailures)("cleans up a failed current reopen without releasing a bound writer: bound=$bound", async ({ bound, released }) => {
  let epoch: number | undefined = 5;
  const tab = { takeOver: async () => ({ role: "editor" as const, epoch: 5 }), epoch: () => epoch, release: vi.fn(() => { epoch = undefined; }), claim: async () => ({ role: "editor" as const, epoch: 5 }) } as unknown as BrowserTabV1;
  const writers = createBrowserDocumentWritersV1(async () => tab), failed = vi.fn(), busy = vi.fn();
  if (bound) await writers.open("a", { handle: {}, instanceId: 1 }, new AbortController().signal, async () => ({}));
  await takeOverSelectedDocumentV1({ current: () => "a", tab: async () => tab, releaseUnused: (owner, id, claimed) => writers.releaseIfUnused(owner, id, claimed), reopen: async () => { throw new Error("open refused"); }, busy, failed });
  using db = new DatabaseSync(":memory:");
  const oracle = db.prepare("select not ? as released").get(Number(bound)) as { released:number };
  expect(oracle.released).toBe(released);
  expect(tab.release).toHaveBeenCalledTimes(released); expect(failed).toHaveBeenCalledTimes(1); expect(busy).not.toHaveBeenCalled();
});

it("lets another tab claim after an unbound takeover reopen fails", async () => {
  const held = new Map<string, object>();
  const locks = { request: async (name: string, _options: LockOptions, run: (lock: Lock | null) => Promise<unknown>) => { if (held.has(name)) return run(null); const token = {}; held.set(name, token); try { return await run({ name, mode: "exclusive" }); } finally { if (held.get(name) === token) held.delete(name); } }, query: async () => ({}) };
  const channel = { postMessage() {}, addEventListener() {}, close() {} };
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  const blobs = { get: async () => undefined, pin: async () => {}, hold: async () => [], acknowledge: async () => ({ released: 0, retained: 0 }) };
  const library = browserLibraryV1(store, blobs, () => "a", locks as never);
  await library.create("A", "drawing");
  const make = (name: string) => createBrowserTabV1({ store, locks: locks as never, channel, tab: name, hooks: { handOver: async () => true, handedOver() {}, lost() {} } });
  const first = make("first"), second = make("second"), writers = createBrowserDocumentWritersV1(async () => first), failed = vi.fn();
  try {
    await takeOverSelectedDocumentV1({ current: () => "a", tab: async () => first, releaseUnused: (owner, id, epoch) => writers.releaseIfUnused(owner, id, epoch), reopen: async () => { throw new Error("open refused"); }, busy: vi.fn(), failed });
    expect(failed).toHaveBeenCalledTimes(1);
    await vi.waitFor(async () => expect((await second.claim("a")).role).toBe("editor"));
  } finally { first.release("a"); second.release("a"); store.close(); }
});

it.each(takeoverRefusal)("reports a takeover failure only on the current document: selected=$selected", async ({ selected, busy: expectedBusy }) => {
  let current = "a";
  const pending = Promise.withResolvers<never>(), denied = new DOMException("denied", "SecurityError");
  const tab = { takeOver: vi.fn(() => pending.promise) } as unknown as BrowserTabV1;
  const busy = vi.fn(), failed = vi.fn(), reopen = vi.fn(async () => true);
  const operation = takeOverSelectedDocumentV1({ current: () => current, tab: async () => tab, releaseUnused: vi.fn(async () => {}), reopen, busy, failed });
  await vi.waitFor(() => expect(tab.takeOver).toHaveBeenCalledTimes(1));
  current = selected; pending.reject(denied); await operation;
  using db = new DatabaseSync(":memory:");
  const oracle = db.prepare("select ? = 'a' as busy").get(selected) as { busy:number };
  expect(oracle.busy).toBe(expectedBusy);
  expect(busy).toHaveBeenCalledTimes(expectedBusy); expect(failed).toHaveBeenCalledWith(denied); expect(reopen).not.toHaveBeenCalled();
});
