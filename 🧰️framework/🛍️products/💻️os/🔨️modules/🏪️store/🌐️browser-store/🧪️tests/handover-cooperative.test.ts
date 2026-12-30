import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../🤝️handover/🧬️schema/🔣️.json" with { type: "json" };
import type { BrowserLocksV1, BrowserStoreChannelV1 } from "../🟦️.ts";
import { createBrowserTabV1 } from "../🤝️handover/🟦️.ts";

const validWire = new Ajv({ strict: true }).compile(schema);

test("wire schema rejects malformed and cross-kind messages", () => {
  expect(validWire({ handover: "ask", id: "document", tab: "writer", request: "request", window: 10 })).toBe(true);
  expect(validWire({ presence: "writer", id: "document" })).toBe(true);
  expect(validWire({ handover: "accept", id: "document", tab: "writer" })).toBe(false);
  expect(validWire({ handover: "handed", id: "document", tab: "writer", request: "request", window: 10 })).toBe(false);
  expect(validWire({ presence: "writer", id: "document", request: "request" })).toBe(false);
});

function environment(route: (message: any) => any = message => message) {
  const held = new Map<string, object>(), queues = new Map<string, (() => void)[]>();
  const request = async <T>(name: string, options: LockOptions, run: (lock: Lock | null) => T | PromiseLike<T>): Promise<T> => {
    if (held.has(name) && options.ifAvailable) return run(null);
    if (held.has(name) && !options.steal) await new Promise<void>(resolve => { const queue = queues.get(name) ?? []; queue.push(resolve); queues.set(name, queue); });
    const token = {}; held.set(name, token);
    try { return await run({ name, mode: "exclusive" }); }
    finally { if (held.get(name) === token) { held.delete(name); queues.get(name)?.shift()?.(); } }
  };
  const locks = { request, query: async () => ({}) } as BrowserLocksV1;
  const listeners = new Set<(event: { data: unknown }) => void>();
  const channel = (): BrowserStoreChannelV1 => {
    let own: ((event: { data: unknown }) => void) | undefined;
    return { addEventListener: (_, listener) => { own = listener; listeners.add(listener); }, postMessage: data => { expect(validWire(data), JSON.stringify(validWire.errors)).toBe(true); const forwarded = route(data); if (forwarded === undefined) return; for (const listener of listeners) if (listener !== own) queueMicrotask(() => listener({ data: forwarded })); }, close: () => { if (own) listeners.delete(own); } };
  };
  const crash = () => { for (const name of [...held.keys()]) { held.delete(name); queues.get(name)?.shift()?.(); } };
  return { locks, channel, crash };
}

test("a saved owner transfers its writer lock to the requester exactly once", async () => {
  const { locks, channel } = environment(), saving = Promise.withResolvers<boolean>(), started = Promise.withResolvers<void>();
  let handed = 0;
  const owner = createBrowserTabV1({ tab: "owner", locks, channel: channel(), store: { claim: async () => 1 }, hooks: { handOver: async () => { started.resolve(); return saving.promise; }, handedOver: () => { handed++; }, lost() {} } });
  const requester = createBrowserTabV1({ tab: "requester", locks, channel: channel(), finishMs: 1000, hearMs: 1000, store: { claim: async () => 2 }, hooks: { handOver: async () => true, handedOver() {}, lost() {} } });
  try {
    expect((await owner.claim("document")).role).toBe("editor");
    const pending = requester.takeOver("document"); await started.promise;
    expect(owner.epoch("document")).toBe(1);
    saving.resolve(true);
    expect(await pending).toEqual({ role: "editor", epoch: 2 });
    expect(owner.epoch("document")).toBeUndefined();
    expect(handed).toBe(1);
    expect((await owner.claim("document")).role).toBe("viewer");
  } finally { saving.resolve(false); owner.release("document"); requester.release("document"); }
});


for (const kind of ["ready", "accept", "stale-accept", "handed", "throw-handed"] as const) test(`handover handles ${kind} message loss or a stale token`, async () => {
  const { locks, channel } = environment(message => {
    if (kind === "throw-handed" && message?.handover === "handed") throw new DOMException("closed", "InvalidStateError");
    if (kind === "stale-accept" && message?.handover === "accept") return { ...message, request: "retired-request" };
    if (message?.handover === kind) return undefined;
    return message;
  });
  let handed = 0, resumed = 0;
  const owner = createBrowserTabV1({ tab: "owner", locks, channel: channel(), store: { claim: async () => 1 }, hooks: { handOver: async () => true, handedOver: () => { handed++; }, handoverCancelled: () => { resumed++; }, lost() {} } });
  const requester = createBrowserTabV1({ tab: "requester", locks, channel: channel(), finishMs: 20, hearMs: 1000, store: { claim: async () => 2 }, hooks: { handOver: async () => true, handedOver() {}, lost() {} } });
  try {
    expect((await owner.claim("document")).role).toBe("editor");
    const result = await requester.takeOver("document");
    await new Promise(resolve => setTimeout(resolve, 0));
    if (kind === "handed" || kind === "throw-handed") {
      expect(result).toEqual({ role: "editor", epoch: 2 });
      expect(owner.epoch("document")).toBeUndefined();
      expect(handed).toBe(1); expect(resumed).toBe(0);
      expect((await owner.claim("document")).role).toBe("viewer");
    } else {
      expect(result.role).toBe("busy");
      expect(owner.epoch("document")).toBe(1);
      expect((await requester.claim("document")).role).toBe("viewer");
      expect(handed).toBe(0); expect(resumed).toBe(1);
    }
  } finally { owner.release("document"); requester.release("document"); }
});


test("competing requesters cannot commit another requester’s save", async () => {
  let losingRequest: any;
  const { locks, channel } = environment(message => { if (message?.handover === "ask" && message.tab === "loser") losingRequest = message; return message; });
  const saving = Promise.withResolvers<boolean>(), started = Promise.withResolvers<void>();
  let handed = 0;
  const owner = createBrowserTabV1({ tab: "owner", locks, channel: channel(), store: { claim: async () => 1 }, hooks: { handOver: async () => { started.resolve(); return saving.promise; }, handedOver: () => { handed++; }, lost() {} } });
  const peer = (tab: string, epoch: number) => createBrowserTabV1({ tab, locks, channel: channel(), finishMs: 1000, hearMs: 1000, store: { claim: async () => epoch }, hooks: { handOver: async () => true, handedOver() {}, lost() {} } });
  const winner = peer("winner", 2), loser = peer("loser", 3);
  try {
    expect((await owner.claim("document")).role).toBe("editor");
    const first = winner.takeOver("document"); await started.promise;
    expect((await loser.takeOver("document")).role).toBe("busy");
    expect(losingRequest).toBeDefined();
    const inject = channel();
    const { window: _window, ...stale } = losingRequest;
    inject.postMessage({ ...stale, handover: "accept" });
    await new Promise(resolve => setTimeout(resolve, 0));
    expect(owner.epoch("document")).toBe(1);
    saving.resolve(true);
    expect(await first).toEqual({ role: "editor", epoch: 2 });
    inject.postMessage({ ...stale, handover: "cancel" });
    await new Promise(resolve => setTimeout(resolve, 0));
    expect(winner.epoch("document")).toBe(2);
    expect((await loser.claim("document")).role).toBe("viewer");
    expect(owner.epoch("document")).toBeUndefined();
    expect(handed).toBe(1);
  } finally { saving.resolve(false); owner.release("document"); winner.release("document"); loser.release("document"); }
});


test("lost cancellation resumes the owner while its unfinished save keeps the guard", async () => {
  const { locks, channel } = environment(message => message?.handover === "cancel" ? undefined : message);
  const saving = Promise.withResolvers<boolean>(), started = Promise.withResolvers<void>(), resumed = Promise.withResolvers<void>();
  let resumes = 0;
  const owner = createBrowserTabV1({ tab: "owner", locks, channel: channel(), store: { claim: async () => 1 }, hooks: { handOver: async () => { started.resolve(); return saving.promise; }, handedOver() {}, handoverCancelled: () => { resumes++; resumed.resolve(); }, lost() {} } });
  const requester = createBrowserTabV1({ tab: "requester", locks, channel: channel(), finishMs: 20, hearMs: 1000, store: { claim: async () => 2 }, hooks: { handOver: async () => true, handedOver() {}, lost() {} } });
  try {
    expect((await owner.claim("document")).role).toBe("editor");
    const pending = requester.takeOver("document"); await started.promise;
    expect((await pending).role).toBe("busy");
    await Promise.race([resumed.promise, new Promise((_, reject) => setTimeout(() => reject(Error("owner did not resume")), 500))]);
    expect(owner.epoch("document")).toBe(1);
    expect(await requester.protect("document", async () => { throw Error("unexpected mutation"); })).toBe("busy");
    expect((await requester.claim("document")).role).toBe("viewer");
    saving.resolve(true); await new Promise(resolve => setTimeout(resolve, 0));
    expect(owner.epoch("document")).toBe(1); expect(resumes).toBe(1);
  } finally { saving.resolve(false); owner.release("document"); requester.release("document"); }
});

test("requester acquires after an owner exits following ready", async () => {
  let crash = () => {}, exited = false, handed = 0;
  const env = environment(message => {
    if (message?.handover === "ready") { exited = true; crash(); }
    if (exited && message?.handover === "accept") return undefined;
    return message;
  });
  crash = env.crash;
  const owner = createBrowserTabV1({ tab: "owner", locks: env.locks, channel: env.channel(), store: { claim: async () => 1 }, hooks: { handOver: async () => true, handedOver: () => { handed++; }, lost() {} } });
  const requester = createBrowserTabV1({ tab: "requester", locks: env.locks, channel: env.channel(), hearMs: 1000, finishMs: 20, store: { claim: async () => 2 }, hooks: { handOver: async () => true, handedOver() {}, lost() {} } });
  try {
    expect((await owner.claim("document")).role).toBe("editor");
    expect(await requester.takeOver("document")).toEqual({ role: "editor", epoch: 2 });
    expect(handed).toBe(0);
  } finally { owner.release("document"); requester.release("document"); }
});
