import { expect, test } from "bun:test";
import { once } from "node:events";
import { createBrowserTabV1, documentsHeldElsewhereV1 } from "../🤝️handover/🟦️.ts";
import fixture from "./writer-presence.json" with { type: "json" };

test("advisory presence prompts a fresh query of exact other-tab writers", async () => {
  const shared = `writer-presence:${crypto.randomUUID()}`;
  const editing = new BroadcastChannel(shared), viewing = new BroadcastChannel(shared);
  const held = new Map<string,string>();
  const locksOf = (clientId:string) => ({
    async request<T>(name:string, options:LockOptions | LockGrantedCallback<T>, callback?:LockGrantedCallback<T>):Promise<Awaited<T>> {
      const run = typeof options === "function" ? options : callback!;
      if (held.has(name)) return await run(null);
      held.set(name,clientId);
      try { return await run({name,mode:"exclusive"}); }
      finally { held.delete(name); }
    },
    async query():Promise<LockManagerSnapshot> { return {held:[...held].map(([name,clientId])=>({name,clientId,mode:"exclusive" as const}))}; },
  });
  const hooks = { handOver: async () => true, handedOver: () => {}, lost: () => {} };
  const store = { claim: async () => 1 };
  const one = createBrowserTabV1({ store, locks:locksOf("one"), hooks, channel:editing });
  const viewerLocks=locksOf("two"), two = createBrowserTabV1({ store, locks:viewerLocks, hooks, channel:viewing });
  const changes = new EventTarget();
  const stop = two.subscribePresence(() => changes.dispatchEvent(new Event("presence")));
  const other="viewer-owned";
  try {
    expect(await two.claim(other)).toEqual({role:"editor",epoch:1});
    expect(await documentsHeldElsewhereV1(viewerLocks)).toEqual(new Set());
    const acquired = once(changes,"presence",{signal:AbortSignal.timeout(1000)});
    expect(await one.claim(fixture.document)).toEqual({role:"editor",epoch:1});
    await acquired;
    expect(await documentsHeldElsewhereV1(viewerLocks)).toEqual(new Set([fixture.document]));
    const released = once(changes,"presence",{signal:AbortSignal.timeout(1000)});
    one.release(fixture.document);
    await released;
    expect(await documentsHeldElsewhereV1(viewerLocks)).toEqual(new Set());
  } finally { stop(); one.release(fixture.document); two.release(other); editing.close(); viewing.close(); }
});
