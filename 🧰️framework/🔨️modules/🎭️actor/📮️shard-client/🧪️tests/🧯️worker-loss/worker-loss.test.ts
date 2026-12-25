/** 🧯️ A worker that dies by itself is replaced and its actors are reported lost, instead of leaving their instances without a worker and without a word. */
import { expect, test } from "bun:test";
import { ShardRequestTransport } from "../../📬️request-transport/🟦️.ts";

function fixture(actorIds: readonly string[]) {
  const calls: unknown[][] = [], workers: { onerror: ((error: unknown) => void) | null }[] = [];
  const state: any = { shards: [], heartbeatSabView: null, pending: new Map(), actorActivations: new Map(), actorShard: new Map(), coreModules: { release: () => {} }, now: () => 0, createWorker: () => { const worker = { onerror: null, onmessage: null, onmessageerror: null, postMessage: () => {}, terminate: () => {} }; workers.push(worker); return worker; }, onShardLost: (index: number, lost: readonly string[]) => calls.push(["lost", index, lost]) };
  const hub: any = { state, effects: { abortOutstandingEffects: () => {} }, routing: { terminate: (index: number) => { const lost = [...state.shards[index].actorIds]; transport.failShard(state.shards[index], new Error("terminated")); return lost; }, rebuild: (index: number) => { calls.push(["rebuild", index]); state.shards[index] = transport.spawnShard(index); } } };
  const transport = new ShardRequestTransport(hub);
  state.shards[0] = transport.spawnShard(0);
  for (const actorId of actorIds) state.shards[0].actorIds.add(actorId);
  return { calls, state, crash: () => workers[0]!.onerror!({ message: "boom" }) };
}

test("a crashed worker with actors is rebuilt and reports them lost", () => {
  const { calls, state, crash } = fixture(["bim#1"]);
  crash();
  expect(calls).toEqual([["rebuild", 0], ["lost", 0, ["bim#1"]]]);
  expect(state.shards[0].available).toBe(true);
});

test("a crashed worker without actors is not rebuilt in a loop", () => {
  const { calls, state, crash } = fixture([]);
  crash();
  expect(calls).toEqual([]);
  expect(state.shards[0].available).toBe(false);
});
