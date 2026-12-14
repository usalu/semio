import { expect, test } from "bun:test";
import { awaitKeeperAcknowledgment, requireKeeperAcknowledgment } from "./scoped-keeper-handshake.ts";
const expected = { ownerPid: 21, ownerStarted: "born", managed: "managed-123", sourceCutDigest: "a".repeat(64), ingressSha256: "b".repeat(64) };
const ack = { version: 1, ...expected, sourceRoot: "/held" };
test("waits for the exact owner cut and ingress acknowledgment", async () => {
  let reads = 0;
  await awaitKeeperAcknowledgment(async () => ++reads === 2 ? ack : undefined, expected, () => true, async () => {});
  expect(reads).toBe(2);
  for (const change of [{ ownerPid: 22 }, { ownerStarted: "other" }, { managed: "managed-124" }, { sourceCutDigest: "c".repeat(64) }, { ingressSha256: "d".repeat(64) }]) expect(() => requireKeeperAcknowledgment({ ...ack, ...change }, expected)).toThrow();
});
test("refuses an exited owner or a missing acknowledgment", async () => {
  await expect(awaitKeeperAcknowledgment(async () => undefined, expected, () => false, async () => {})).rejects.toThrow("Owner exited");
  let time = 0;
  await expect(awaitKeeperAcknowledgment(async () => undefined, expected, () => true, async () => { time++; }, () => time, 2)).rejects.toThrow("timed out");
});
