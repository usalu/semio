import { strict as assert } from "node:assert";
import { isAbsolute } from "node:path";

export type KeeperExpected = { ownerPid: number; ownerStarted: string; managed: string; sourceCutDigest: string; ingressSha256: string };
export function requireKeeperAcknowledgment(value: unknown, expected: KeeperExpected): void {
  assert.ok(value && typeof value === "object", "Keeper acknowledgment required");
  const row = value as Record<string, unknown>;
  assert.equal(row.version, 1);
  assert.equal(row.ownerPid, expected.ownerPid);
  assert.equal(row.ownerStarted, expected.ownerStarted);
  assert.equal(row.managed, expected.managed);
  assert.equal(row.sourceCutDigest, expected.sourceCutDigest);
  assert.equal(row.ingressSha256, expected.ingressSha256);
  assert.ok(typeof row.sourceRoot === "string" && isAbsolute(row.sourceRoot) && typeof row.ingressSha256 === "string" && /^[a-f0-9]{64}$/u.test(row.ingressSha256));
}
export async function awaitKeeperAcknowledgment(read: () => Promise<unknown | undefined>, expected: KeeperExpected, live: () => boolean, pause: () => Promise<void>, now: () => number = Date.now, timeoutMs = 60_000): Promise<void> {
  const deadline = now() + timeoutMs;
  while (now() < deadline) {
    assert.ok(live(), "Owner exited before source custody");
    const value = await read();
    if (value !== undefined) { requireKeeperAcknowledgment(value, expected); return; }
    await pause();
  }
  throw new Error("Source keeper acknowledgment timed out");
}
