import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { ShardInstanceLifecycles } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🚪️instance-lifecycle/🟦️.ts";
import { encodeActorInstanceLifecycle } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🚪️lifetime/🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧪️shardclient-reserved-response-settlement/🔒️captured-instance-lifecycle/🧫️fixtures/⏱️timer.json", import.meta.url), "utf8"));
const actorId = "fixture";
const slot = { index: 0, available: true };
const activation = { actorId, slot, generation: 1n, operationGeneration: 1n, lastGuestLifetime: 0n, instance: null, close: null, returned: null, available: true };
const state = { requestSeq: 0, actorActivations: new Map([[actorId, activation]]), instanceLifecycles: new Map(), outstandingEffectsByActor: new Map(), shards: [slot] };
const events: { kind: string; payload: unknown }[] = [];
const observed: unknown[] = [];
let response: unknown;
const lifecycles = new ShardInstanceLifecycles({
  state,
  activations: {
    activationIsActive: () => true,
    captureActorActivation: () => ({ assertActive() { assert.equal(activation.operationGeneration, 1n); } }),
  },
  transport: {
    nextRequestId: () => String(++state.requestSeq),
    async send(_slot, request) { events.push(...request.events); return response; },
  },
  uiAcknowledgements: { recordInstanceTurn(_, result) { observed.push(result); } },
} as ConstructorParameters<typeof ShardInstanceLifecycles>[0]);
const lease = lifecycles.captureInstanceLifecycle(actorId, 7);
const budget = {} as Parameters<typeof lease.poll>[0];
const idle = { status: { tag: "idle" } };
response = idle;
await lease.open({ appId: "fixture", purpose: { tag: "ordinary" }, actor: "fixture", config: [], assets: [], capabilities: [], quotas: [] }, budget);
const phases = [lease.progress().kind];
const captured = { kind: "captured", lifetime: { activationGeneration: 1n, instanceId: 7, guestLifetime: 13n }, requestSequence: lease.openRequest.requestSequence } as const;
const tick = { ...idle, lifecycleReceipt: encodeActorInstanceLifecycle(captured) };
const id = BigInt(fixture.timerId);
await assert.rejects(lease.pollTimer(id + 1n, budget), /actor-lifecycle.timer-id/);
let settle!: (result: typeof tick) => void;
response = new Promise<typeof tick>(resolve => { settle = resolve; });
const dispatched = lease.pollTimer(id, budget);
await assert.rejects(lease.pollTimer(id, budget), /actor-lifecycle.turn-already-pending/);
settle(tick);
assert.equal(await dispatched, tick);
phases.push(lease.progress().kind);
assert.deepEqual(lease.pendingReceipt, captured);
response = idle;
await lease.acknowledge(captured, budget);
phases.push(lease.progress().kind);
lease.beginClose();
phases.push(lease.progress().kind);
await assert.rejects(lease.pollTimer(id, budget), /actor-lifecycle.timer-after-close/);
assert.deepEqual(events.map(event => event.kind), fixture.eventKinds);
assert.deepEqual(events[1].payload, { id });
assert.deepEqual(phases, fixture.phases);
assert.deepEqual(observed, [idle, tick, idle]);
console.log("Lifecycle timer crossing preserved u64 identity, raw turn, receipt and close boundary");
