/** 🔒️ Captured instance close retries preserve exact receipt authority. */
import { expect, test } from "bun:test";
import { fixtureOriginalWorkStock } from "@semio-tech/framework-actor/retained-turn/bootstrap/testing/fixtures";
import { shardClientTestDependenciesV1 } from "../../🟦️.ts";
import type { ActorInstanceLifecycleReceipt } from "../../../🚪️lifetime/🟦️.ts";

test("sends an admitted close and exact acknowledgement once while polling pending receipts", async () => {
  const { ShardClient, OwnedResidentLedger, encodeActorInstanceLifecycle } = shardClientTestDependenciesV1();
  const budget = { fuel: 1000, wallMs: 4, memoryBytes: 1 << 20, uiNodes: 100, mailboxLen: 16, maxEffects: 8, maxPatchBytes: 1 << 16, maxFrames: 8 };
  const worker = { sent: [] as unknown[], onmessage: null as ((event: { data: unknown }) => void) | null, onerror: null, onmessageerror: null, postMessage(message: unknown) { this.sent.push(message); }, terminate() {}, deliver(message: unknown) { this.onmessage?.({ data: message }); } };
  const client = new ShardClient({ originalWorkStock: fixtureOriginalWorkStock(), residentLedger: new OwnedResidentLedger({ bytes: 1048576, slots: 4096, owners: 4096, control: { bytes: 65536, slots: 256, owners: 256 } }), shardCount: 1, createWorker: () => worker, now: () => 0 });
  const activated = client.activate("captured", "https://fixture.invalid/actor.js", [], budget);
  for (let hop = 0; hop < 32; hop++) await Promise.resolve();
  const deliver = (value: unknown) => worker.deliver({ kind: "result", requestId: (worker.sent.at(-1) as { requestId: string }).requestId, ok: true, value });
  deliver(undefined); await activated;
  const lease = client.captureInstanceLifecycle("captured", 7);
  const answer = async (pending: Promise<unknown>, receipt?: ActorInstanceLifecycleReceipt) => { deliver({ status: { tag: "idle" }, lifecycleReceipt: receipt ? encodeActorInstanceLifecycle(receipt) : undefined }); return pending; };
  const captured: ActorInstanceLifecycleReceipt = { kind: "captured", lifetime: { activationGeneration: lease.activation.activationGeneration, instanceId: 7, guestLifetime: 13n }, requestSequence: lease.openRequest.requestSequence };
  await answer(lease.open({ appId: "fixture", purpose: { tag: "ordinary" }, actor: "fixture", config: new Uint8Array(), assets: [], capabilities: [], quotas: new Uint8Array() }, budget), captured);
  await answer(lease.acknowledge(captured, budget));
  const close = lease.beginClose(), refused = lease.close(budget);
  const rejected = refused.then(() => undefined, () => undefined).then(() => expect(refused).rejects.toThrow("actor-lifecycle.turn-not-admitted"));
  deliver({ status: { tag: "faulted" } }); await rejected;
  const start = worker.sent.length; await answer(lease.close(budget)); await answer(lease.close(budget));
  const accepted: ActorInstanceLifecycleReceipt = { kind: "accepted", lifetime: captured.lifetime, requestSequence: close.requestSequence, closeGeneration: 41n };
  await answer(lease.close(budget), accepted); expect(lease.pendingReceipt).toEqual(accepted);
  const refusedAck = lease.acknowledge(accepted, budget), rejectedAck = refusedAck.then(() => undefined, () => undefined).then(() => expect(refusedAck).rejects.toThrow("actor-lifecycle.ack-not-admitted"));
  deliver({ status: { tag: "faulted" } }); await rejectedAck;
  await answer(lease.acknowledge(accepted, budget), accepted); await answer(lease.acknowledge(accepted, budget), accepted);
  const retired: ActorInstanceLifecycleReceipt = { ...accepted, kind: "retired" }; await answer(lease.acknowledge(accepted, budget), retired);
  expect(lease.pendingReceipt).toEqual(retired);
  expect(worker.sent.slice(start).map(value => (value as { events?: { kind: string }[] }).events?.map(event => event.kind))).toEqual([["instance-close"], [], [], ["instance-lifecycle-ack"], ["instance-lifecycle-ack"], [], []]);
  client.disposeAll();
});
