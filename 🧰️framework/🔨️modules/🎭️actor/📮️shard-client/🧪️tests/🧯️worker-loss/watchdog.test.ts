/** 🐕️ A silent outstanding turn retires its worker once and no old reply can settle the replacement. */
import { expect, test } from "bun:test";
import { fixtureOriginalWorkStock } from "@semio-tech/framework-actor/retained-turn/bootstrap/testing/fixtures";
import { shardClientTestDependenciesV1 } from "../../🟦️.ts";
import law from "./watchdog.json";

test("watchdog rejects a silent request and ignores old-worker replies", async () => {
  const { ShardClient, OwnedResidentLedger } = shardClientTestDependenciesV1();
  const budget = { fuel: 1000, wallMs: 4, memoryBytes: 1 << 20, uiNodes: 100, mailboxLen: 16, maxEffects: 8, maxPatchBytes: 1 << 16, maxFrames: 8 };
  const workers: ReturnType<typeof worker>[] = [], losses: { index: number; actors: readonly string[] }[] = [];
  let now = 0;
  function worker() {
    return { sent: [] as any[], terminations: 0, onmessage: null as ((event: { data: unknown }) => void) | null, onerror: null, onmessageerror: null,
      postMessage(message: unknown) { this.sent.push(message); }, terminate() { this.terminations++; }, deliver(message: unknown) { this.onmessage!({ data: message }); } };
  }
  const client = new ShardClient({ originalWorkStock: fixtureOriginalWorkStock(), residentLedger: new OwnedResidentLedger({ bytes: 1048576, slots: 4096, owners: 4096, control: { bytes: 65536, slots: 256, owners: 256 } }), shardCount: 1,
    createWorker: () => { const next = worker(); workers.push(next); return next as any; }, now: () => now, heartbeatTimeoutMs: law.timeoutMs, firstTurnTimeoutMs: law.timeoutMs,
    onShardLost: (index, actors) => losses.push({ index, actors: [...actors] }) });
  const flush = async () => { for (let hop = 0; hop < 32; hop++) await Promise.resolve(); };
  const opening = client.activate(law.actor, "https://fixture.invalid/actor.js", [], budget);
  await flush();
  workers[0]!.deliver({ kind: "result", requestId: workers[0]!.sent.at(-1).requestId, ok: true, value: undefined });
  await opening;
  const pending = client.turn(law.actor, [], budget).then(() => "resolved", (error: Error) => error.message);
  await flush();
  const old = workers[0]!, oldRequest = old.sent.at(-1);
  expect(oldRequest.kind).toBe("turn");
  for (const tick of law.clockMs) { now = tick; client.checkHeartbeats(now); }
  expect(await pending).toContain("terminated");
  expect(old.terminations).toBe(1);
  expect(losses).toEqual([{ index: 0, actors: [law.actor] }]);
  expect(workers).toHaveLength(2);
  now = law.idleCheckMs; client.checkHeartbeats(now);
  expect(old.terminations).toBe(1); expect(losses).toHaveLength(1);
  let settled = false;
  const replacement = client.activate(law.replacement, "https://fixture.invalid/actor.js", [], budget).then(() => { settled = true; });
  await flush();
  const fresh = workers[1]!, request = fresh.sent.at(-1);
  old.deliver({ kind: "result", requestId: oldRequest.requestId, ok: true, value: undefined });
  old.deliver({ kind: "result", requestId: request.requestId, ok: true, value: undefined });
  await flush(); expect(settled).toBe(false);
  fresh.deliver({ kind: "result", requestId: request.requestId, ok: true, value: undefined });
  await replacement; expect(settled).toBe(true); expect(losses).toHaveLength(1);
  client.disposeAll();
});
