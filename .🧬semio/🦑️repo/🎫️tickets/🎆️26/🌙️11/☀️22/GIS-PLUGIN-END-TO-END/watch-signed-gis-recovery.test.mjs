import assert from "node:assert/strict";
import { test } from "node:test";
import { waitForSignedGisRecovery } from "./watch-signed-gis-recovery.mjs";

test("waits for the dependency file and managed Bun before admitting the signed attempt", async () => {
  const events = [];
  let tick = 0;
  let successfulReads = 0;
  const signal = new AbortController().signal;
  const value = await waitForSignedGisRecovery({
    signal, deadline: 120, now: () => tick,
    checkPackage: async options => {
      events.push("package");
      assert.equal(options.signal, signal);
      assert(options.timeout <= 120 - tick);
      return tick > 0;
    },
    checkRuntime: async () => {
      events.push("runtime");
      return ++successfulReads === 2;
    },
    pause: async milliseconds => { events.push("pause"); tick += milliseconds; },
    intervalMilliseconds: 10,
  });
  assert.equal(value, "ready");
  assert.deepEqual(events, ["package", "pause", "package", "runtime", "pause", "package", "runtime"]);
});

test("ends at its wait deadline without trying Bun when the dependency is unreadable", async () => {
  let tick = 0;
  const signal = new AbortController().signal;
  const value = await waitForSignedGisRecovery({
    signal, deadline: 23, now: () => tick,
    checkPackage: async () => false,
    checkRuntime: async () => assert.fail("runtime cannot be probed while dependency reads fail"),
    pause: async milliseconds => { tick += milliseconds; },
    intervalMilliseconds: 10,
  });
  assert.equal(value, "timeout");
  assert.equal(tick, 23);
});

test("a cancellation during an observation prevents supervisor admission", async () => {
  const control = new AbortController();
  const outcome = await waitForSignedGisRecovery({
    signal: control.signal, deadline: 80, now: () => 0,
    checkPackage: async () => { control.abort(); return true; },
    checkRuntime: async () => assert.fail("a cancelled wait cannot probe the runtime"),
    pause: async () => assert.fail("a cancelled wait cannot pause"),
  });
  assert.equal(outcome, "cancelled");
});
