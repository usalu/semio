import { expect, test } from "bun:test";
import type { BrowserLocksV1, BrowserStoreChannelV1 } from "../🟦️.ts";
import { createBrowserTabV1 } from "../🤝️handover/🟦️.ts";
import fixture from "./protected-document.json" with { type: "json" };

function peers(available: boolean) {
  const active = new Set<string>();
  const listeners = new Map<string, (event: { data: unknown }) => void>();
  const request = async <T>(name: string, options: LockOptions, run: (lock: Lock | null) => T | PromiseLike<T>): Promise<T> => {
    expect(options.ifAvailable).toBe(true);
    if (active.has(name)) return run(null);
    const lock: Lock = { name, mode: "exclusive" };
    active.add(name);
    try { return await run(lock); }
    finally { active.delete(name); }
  };
  const locks = { request, query: async () => ({}) } as BrowserLocksV1;
  const peer = (name: string) => {
    const channel: BrowserStoreChannelV1 = {
      addEventListener: (_, listener) => { listeners.set(name, listener); },
      postMessage: (data) => { for (const [other, listener] of listeners) if (other !== name) listener({ data }); },
      close: () => { listeners.delete(name); },
    };
    return createBrowserTabV1({ tab: name, hearMs: 20, store: { claim: async () => 1 }, locks: available ? locks : undefined, channel, hooks: { handOver: async () => false, handedOver() {}, lost() {} } });
  };
  return [peer("writer"), peer("other")] as const;
}

for (const law of fixture.cases) {
  test(law.id, async () => {
    const [writer, other] = peers(law.locks);
    if (law.writer) expect((await writer.claim("document")).role).toBe("editor");
    let entered = false;
    const result = await other.protect("document", async () => {
      entered = true;
      expect((await writer.claim("document")).role).toBe("viewer");
      if (law.task === "throw") throw Error("mutation refused");
    }).catch((error: unknown) => {
      expect(error).toEqual(Error("mutation refused"));
      return "failed";
    });
    expect(result).toBe(law.result);
    expect(entered).toBe(law.result === "done" || law.result === "failed");
    if (law.locks && !law.writer) expect((await writer.claim("document")).role).toBe("editor");
    writer.release("document");
  });
}

test("writer presence is an advisory signal after lock transitions", async () => {
  const [writer, other] = peers(true);
  let arrivals = 0;
  let changed = Promise.withResolvers<void>();
  const stop = other.subscribePresence(() => { arrivals += 1; changed.resolve(); });
  await writer.claim("document");
  await changed.promise;
  expect(arrivals).toBe(1);
  changed = Promise.withResolvers<void>();
  writer.release("document");
  await changed.promise;
  expect(arrivals).toBe(2);
  stop();
  await writer.claim("document");
  expect(arrivals).toBe(2);
  writer.release("document");
});

test("an active protected mutation answers a takeover as busy", async () => {
  const [writer, other] = peers(true);
  const started = Promise.withResolvers<void>();
  const finish = Promise.withResolvers<void>();
  const operation = other.protect("document", async () => {
    started.resolve();
    await finish.promise;
  });
  await started.promise;
  try { expect(await writer.takeOver("document")).toEqual({ role: "busy" }); }
  finally { finish.resolve(); }
  expect(await operation).toBe("done");
  expect((await writer.claim("document")).role).toBe("editor");
  writer.release("document");
});
