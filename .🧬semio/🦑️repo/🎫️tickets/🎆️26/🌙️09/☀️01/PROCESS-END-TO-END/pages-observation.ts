import assert from "node:assert/strict";

type Snapshot = { requests: number; transferBytes: number; time: number };

/** 🧭 Checks that deferred Workshop parts were not requested before demand. */
export function assertDeferredUnused(requested: ReadonlySet<string>): void {
  assert.deepEqual([...requested].sort(), [], "Process requested optional Workshop cores before Workshop demand");
}

/** ⏱️ Summarizes one catalog visibility interval. */
export function catalogDelta(before: Snapshot, after: Snapshot) {
  return { requests: after.requests - before.requests, transferBytes: after.transferBytes - before.transferBytes, visibleMs: Math.round(after.time - before.time) };
}
