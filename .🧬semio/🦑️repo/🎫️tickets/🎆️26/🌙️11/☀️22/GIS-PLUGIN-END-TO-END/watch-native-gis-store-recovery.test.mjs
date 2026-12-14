import { test } from "node:test";
import assert from "node:assert/strict";
import { runRecovery } from "./watch-native-gis-store-recovery.mjs";

function fixture(overrides = {}) {
  let now = 0;
  const events = [];
  const controller = new AbortController();
  const options = {
    now: () => now, deadline: 100, signal: controller.signal,
    currentPublication: async () => false, namespaceWorks: async () => false,
    quietReserve: async () => true, warm: async () => 0,
    pause: async () => { now = 100; }, emit: event => events.push(event),
    ...overrides,
  };
  return { options, events, controller };
}

test("only an authoritative current receipt returns success", async () => {
  const f = fixture({ currentPublication: async () => true });
  assert.equal(await runRecovery(f.options), "ready");
  assert.deepEqual(f.events, [{ event: "native-mcp-recovery-publication-ready" }]);
});

test("successful warm child without a current receipt times out", async () => {
  let reads = 0;
  const f = fixture({ namespaceWorks: async () => true, currentPublication: async () => { reads++; return false; } });
  assert.equal(await runRecovery(f.options), "timeout");
  assert.equal(reads, 2);
  assert.deepEqual(f.events.at(-1), { event: "native-mcp-recovery-timeout" });
});

test("warm completion requires and accepts a fresh receipt", async () => {
  let reads = 0;
  const f = fixture({ namespaceWorks: async () => true, currentPublication: async () => ++reads === 2 });
  assert.equal(await runRecovery(f.options), "ready");
  assert.equal(reads, 2);
});

test("cancellation is distinct and never succeeds", async () => {
  const f = fixture();
  f.controller.abort();
  assert.equal(await runRecovery(f.options), "cancelled");
  assert.deepEqual(f.events, [{ event: "native-mcp-recovery-cancelled" }]);
});

test("a hung observation is bounded by the deadline", async () => {
  const f = fixture({ now: Date.now, deadline: Date.now() + 30, currentPublication: () => new Promise(() => {}) });
  assert.equal(await runRecovery(f.options), "timeout");
});

test("cancellation interrupts a hung observation", async () => {
  const f = fixture({ now: Date.now, deadline: Date.now() + 5000, currentPublication: () => new Promise(() => {}) });
  setTimeout(() => f.controller.abort(), 20);
  assert.equal(await runRecovery(f.options), "cancelled");
});
