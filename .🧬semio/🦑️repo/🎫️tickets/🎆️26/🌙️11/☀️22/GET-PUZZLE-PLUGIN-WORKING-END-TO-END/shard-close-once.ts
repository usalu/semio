/** 🧪️ Drives the actual shard lifecycle owner through pending and refused close turns. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { ShardInstanceLifecycles } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🚪️instance-lifecycle/🟦️.ts";
import { encodeActorInstanceLifecycle } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🚪️lifetime/🟦️.ts";

const law = JSON.parse(readFileSync(new URL("./shard-close-once.json", import.meta.url), "utf8"));
const slot = { index: 0, available: true };
const activation:any = { actorId: "fixture", generation: 1n, instance: null, close: null, available: true, slot, returned: null, lastGuestLifetime: 0n, operationGeneration: 0n };
const state:any = { actorActivations: new Map([["fixture", activation]]), instanceLifecycles: new Map(), shards: [slot], requestSeq: 0, outstandingEffectsByActor: new Map() };
const sent:any[] = []; let failure:unknown; let result:any = { status: { tag: "idle" } }; let cancelled=0;
const hub:any = { state, activations: { activationIsActive: () => true, captureActorActivation: () => ({ assertActive() {} }) }, transport: { nextRequestId: () => String(++state.requestSeq), send: async (_slot:any, message:any, _id:any, posted:any) => { if (failure) { const error=failure; failure=undefined; throw error; } posted(); sent.push(message); return result; } }, uiAcknowledgements: { recordInstanceTurn() {} }, effects: { cancelOneEffect(ledger:any) { cancelled++; ledger.head=null; } } };
const lifecycle = new ShardInstanceLifecycles(hub); const lease = lifecycle.captureInstanceLifecycle("fixture", 7); const budget:any = {};
const captured:any = { kind: "captured", lifetime: { activationGeneration: 1n, instanceId: 7, guestLifetime: BigInt(law.guestLifetime) }, requestSequence: lease.openRequest.requestSequence };
result = { status: { tag: "idle" }, lifecycleReceipt: encodeActorInstanceLifecycle(captured) };
await lease.open({ appId: "fixture", purpose: { tag: "ordinary" }, actor: "fixture", config: new Uint8Array(), assets: [], capabilities: [], quotas: new Uint8Array() }, budget);
result = { status: { tag: "idle" } }; await lease.acknowledge(captured, budget);
state.outstandingEffectsByActor.set("fixture", { activation, head: {} });
const close = lease.beginClose();
failure = new Error("fixture pre-admission refusal"); await assert.rejects(lease.close(budget), /pre-admission refusal/);
assert.equal(cancelled,1); assert.equal(state.outstandingEffectsByActor.size,0);
result = { status: { tag: "faulted" } }; await assert.rejects(lease.close(budget), /turn-not-admitted/);
assert.equal(sent.at(-1).events[0].payload,close);
const start=sent.length;
for (const status of law.statuses) { result = { status: { tag: status } }; await lease.close(budget); assert.equal(lease.beginClose(), close); }
assert.deepEqual(sent.slice(start).map(message => message.events.map((event:any) => event.kind)), law.events);
assert.equal(sent[start].events[0].payload, close);
const accepted:any = { kind: "accepted", lifetime: captured.lifetime, requestSequence: close.requestSequence, closeGeneration: BigInt(law.closeGeneration) };
result = { status: { tag: "idle" }, lifecycleReceipt: encodeActorInstanceLifecycle(accepted) }; await lease.close(budget); assert.deepEqual(lease.pendingReceipt, accepted);
await assert.rejects(lease.close(budget), /receipt-ack-required/);
const beforeForeign=sent.length; await assert.rejects(lease.acknowledge({...accepted,closeGeneration:accepted.closeGeneration+1n},budget), /ack-mismatch/); assert.equal(sent.length,beforeForeign);
failure = new Error("fixture ack pre-admission refusal"); await assert.rejects(lease.acknowledge(accepted,budget), /ack pre-admission refusal/);
result = { status: { tag: "faulted" } }; await assert.rejects(lease.acknowledge(accepted,budget), /ack-not-admitted/);
assert.deepEqual(sent.at(-1).events[0].payload.receipt,accepted);
const ackStart=sent.length;
for (const status of law.statuses) { result={status:{tag:status},lifecycleReceipt:encodeActorInstanceLifecycle(accepted)}; await lease.acknowledge(accepted,budget); assert.deepEqual(lease.pendingReceipt,accepted); }
assert.deepEqual(sent.slice(ackStart).map(message=>message.events.map((event:any)=>event.kind)),law.ackEvents);
result = { status: { tag: "idle" } }; await lease.acknowledge(accepted,budget);
slot.available=false; const beforeLoss=sent.length; await assert.rejects(lease.close(budget), /worker-lost/); assert.equal(sent.length,beforeLoss); slot.available=true;
const retired:any = { ...accepted, kind: "retired" };
result = { status: { tag: "idle" }, lifecycleReceipt: encodeActorInstanceLifecycle(retired) }; await lease.close(budget);
assert.deepEqual(sent.at(-1).events,[]); assert.deepEqual(lease.pendingReceipt,retired);
await assert.rejects(lease.acknowledge(retired,budget), /host-retirement-pending/);
console.log("shard close admitted once and preserved its exact pending receipt");
