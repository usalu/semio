import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import type { BrowserLocksV1 } from "../🟦️.ts";
import { createBrowserTabV1 } from "../🤝️handover/🟦️.ts";
import fixture from "./handover-claim-release.json" with { type: "json" };

function tabs(waitForFirst?: () => Promise<void>, silent = false) {
  const held = new Map<string, object>();
  let steals = 0;
  const locks = {
    async request<T>(name: string, options: LockOptions, run: (lock: Lock | null) => T | PromiseLike<T>) {
      if (options.steal) steals++;
      if (held.has(name) && !options.steal) return run(null);
      const token = {};
      held.set(name, token);
      try { return await run({ name, mode: "exclusive" }); }
      finally { if (held.get(name) === token) held.delete(name); }
    },
    query: async () => ({})
  } as BrowserLocksV1;
  const name = `claim-release:${crypto.randomUUID()}`;
  const firstChannel = new BroadcastChannel(name), secondChannel = new BroadcastChannel(name);
  const hooks = { handOver: async () => false, handedOver() {}, lost() {} };
  if (silent) {
    firstChannel.postMessage = () => {};
    secondChannel.postMessage = () => {};
  }
  let epoch = 0;
  const first = createBrowserTabV1({
    tab: "first", locks, channel: firstChannel, hooks,
    store: { claim: async () => { await waitForFirst?.(); return ++epoch; } }
  });
  const second = createBrowserTabV1({
    tab: "second", locks, channel: secondChannel, hooks, hearMs: 5,
    store: { claim: async () => ++epoch }
  });
  return { first, second, claimed: () => epoch, steals: () => steals, close() {
    first.release(fixture.document); second.release(fixture.document);
    firstChannel.close(); secondChannel.close();
  } };
}

test("closing before the lock is granted prevents an abandoned editor claim", async () => {
  const state = tabs();
  try {
    const starting = state.first.claim(fixture.document);
    state.first.release(fixture.document);
    const first = await starting;
    const second = await state.second.claim(fixture.document);
    expect({ first: first.role, second: second.role, storeClaims: state.claimed() }).toEqual(fixture.beforeLock);
    expect(state.first.epoch(fixture.document)).toBeUndefined();
  } finally { state.close(); }
});

test("closing during epoch admission preserves the lock until the write settles", async () => {
  const entered = Promise.withResolvers<void>();
  const finish = Promise.withResolvers<void>();
  const state = tabs(() => { entered.resolve(); return finish.promise; });
  try {
    const starting = state.first.claim(fixture.document);
    await entered.promise;
    state.first.release(fixture.document);
    const contender = await state.second.claim(fixture.document);
    finish.resolve();
    const first = await starting;
    const second = await state.second.claim(fixture.document);

    using oracle = new Database(":memory:");
    oracle.run("CREATE TABLE permit (document TEXT PRIMARY KEY, owner TEXT)");
    const claim = oracle.prepare("INSERT OR IGNORE INTO permit VALUES (?, ?)");
    expect(claim.run(fixture.document, "first").changes).toBe(1);
    const blocked = claim.run(fixture.document, "second").changes;
    oracle.run("DELETE FROM permit WHERE document = ? AND owner = 'first'", [fixture.document]);
    const granted = claim.run(fixture.document, "second").changes;
    expect(blocked ? "editor" : "viewer").toBe(fixture.duringEpoch.contender);
    expect(granted ? "editor" : "viewer").toBe(fixture.duringEpoch.second);

    expect({ first: first.role, contender: contender.role, second: second.role, storeClaims: state.claimed() }).toEqual(fixture.duringEpoch);
    expect(state.first.epoch(fixture.document)).toBeUndefined();
  } finally { finish.resolve(); state.close(); }
});

test("a silent claimant cannot be forced out while its epoch is being admitted", async () => {
  const entered = Promise.withResolvers<void>();
  const finish = Promise.withResolvers<void>();
  const state = tabs(() => { entered.resolve(); return finish.promise; }, true);
  try {
    const starting = state.first.claim(fixture.document);
    await entered.promise;
    const contender = await state.second.takeOver(fixture.document);
    finish.resolve();
    const first = await starting;
    expect({ first: first.role, takeover: contender.role, steals: state.steals(), storeClaims: state.claimed() }).toEqual(fixture.silentTakeover);
    expect(state.first.epoch(fixture.document)).toBe(1);
  } finally { finish.resolve(); state.close(); }
});

test("closing a reopened drawing cancels its queued admission", async () => {
  const entered = Promise.withResolvers<void>();
  const finish = Promise.withResolvers<void>();
  const state = tabs(() => { entered.resolve(); return finish.promise; });
  try {
    const first = state.first.claim(fixture.document);
    await entered.promise;
    state.first.release(fixture.document);
    const reopened = state.first.claim(fixture.document);
    state.first.release(fixture.document);
    finish.resolve();
    const firstRole = (await first).role, reopenedRole = (await reopened).role;
    expect(state.first.epoch(fixture.document)).toBeUndefined();
    const secondRole = (await state.second.claim(fixture.document)).role;
    expect({ first: firstRole, reopened: reopenedRole, second: secondRole, storeClaims: state.claimed() }).toEqual(fixture.repeatedClose);
    using oracle = new Database(":memory:");
    oracle.run("CREATE TABLE permit (document TEXT PRIMARY KEY, owner TEXT)");
    const claim = oracle.prepare("INSERT OR IGNORE INTO permit VALUES (?, ?)");
    expect(claim.run(fixture.document, "second").changes ? "editor" : "viewer").toBe(fixture.repeatedClose.second);
  } finally { finish.resolve(); state.close(); }
});
