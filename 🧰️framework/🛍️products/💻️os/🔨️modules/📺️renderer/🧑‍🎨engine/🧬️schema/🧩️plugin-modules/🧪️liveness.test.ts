import { expect, test } from "bun:test";
import { withDescriptorLivenessV1 } from "./🫀️liveness.ts";

test("withdraws an idle reader even when it ignores cancellation", async () => {
  let signal: AbortSignal | undefined;
  await expect(withDescriptorLivenessV1(s => { signal = s; return new Promise(() => {}); }, undefined, { idleMs: 10, ceilingMs: 100 })).rejects.toThrow("idle");
  expect(signal?.aborted).toBe(true);
});

test("parent cancellation wins and successful readers stop progress", async () => {
  const parent = new AbortController();
  const reason = new Error("owner retired");
  const pending = withDescriptorLivenessV1(() => new Promise(() => {}), parent.signal);
  await Promise.resolve();
  parent.abort(reason);
  await expect(pending).rejects.toBe(reason);
  let progress = () => {}, calls = 0;
  expect(await withDescriptorLivenessV1(async (_, beat) => { progress = beat; return "ok"; }, undefined, { onProgress: () => { calls++; } })).toBe("ok");
  progress();
  expect(calls).toBe(0);
});
