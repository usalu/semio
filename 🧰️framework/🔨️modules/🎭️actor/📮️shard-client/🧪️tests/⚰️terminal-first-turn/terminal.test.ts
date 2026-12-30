/** ⚰️ An actor whose first turn ends in a terminal Poll failure, before any document is bound, is announced once to the trap registry. */
import { expect, test } from "bun:test";
import { fixtureOriginalWorkStock } from "@semio-tech/framework-actor/retained-turn/bootstrap/testing/fixtures";
import { shardClientTestDependenciesV1 } from "../../🟦️.ts";
import { createActorTrapRegistryV1 } from "../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/actor-trap.ts";

test("a terminal first turn reaches the automatic restart, once, also after the worker's own fault report", async () => {
  const { ShardClient, OwnedResidentLedger } = shardClientTestDependenciesV1();
  const budget = { fuel: 1000, wallMs: 4, memoryBytes: 1 << 20, uiNodes: 100, mailboxLen: 16, maxEffects: 8, maxPatchBytes: 1 << 16, maxFrames: 8 };
  const worker = { sent: [] as any[], onmessage: null as ((event: { data: unknown }) => void) | null, onerror: null, onmessageerror: null, postMessage(message: unknown) { this.sent.push(message); }, terminate() {}, deliver(message: unknown) { this.onmessage!({ data: message }); } };
  const registry = createActorTrapRegistryV1({ pluginOfActor: () => "raster", client: () => ({ shardIndexFor: () => 0, terminate: () => ["captured"], rebuild: () => {} }), shardLost: () => {} });
  const seen: boolean[] = [], restarted: boolean[] = [];
  registry.subscribe(({ pluginId, automatic }) => { seen.push(automatic); if (automatic && registry.admitsAutomaticRestart(pluginId, 0)) restarted.push(registry.restart(pluginId)); });
  const client = new ShardClient({ originalWorkStock: fixtureOriginalWorkStock(), residentLedger: new OwnedResidentLedger({ bytes: 1048576, slots: 4096, owners: 4096, control: { bytes: 65536, slots: 256, owners: 256 } }), shardCount: 1, createWorker: () => worker as any,
    onActorTrap: (actorId, message) => registry.trapped(actorId, message), onActorTerminal: (actorId, message) => registry.trapped(actorId, message, true) });
  const activated = client.activate("captured", "https://fixture.invalid/actor.js", [], budget);
  for (let hop = 0; hop < 32; hop++) await Promise.resolve();
  worker.deliver({ kind: "result", requestId: worker.sent.at(-1).requestId, ok: true, value: undefined });
  await activated;
  const lease = client.captureInstanceLifecycle("captured", 7);
  const opening = lease.open({ appId: "fixture", purpose: { tag: "ordinary" }, actor: "fixture", config: new Uint8Array(), assets: [], capabilities: [], quotas: new Uint8Array() }, budget);
  const refused = opening.then(() => "resolved", (error: Error) => error.message);
  for (let hop = 0; hop < 32; hop++) await Promise.resolve();
  const turn = worker.sent.at(-1);
  expect(turn.kind).toBe("turn");
  worker.deliver({ kind: "worker-fault", source: "handler", phase: "turn", actorId: "captured", message: "original-turn.native-return-refused" });
  worker.deliver({ kind: "result", requestId: turn.requestId, ok: false, error: "original-turn.native-return-refused", terminalActor: { actorId: "captured", activationGeneration: lease.activation.activationGeneration } });
  expect(await refused).toContain("native-return-refused");
  expect(seen).toEqual([false, true]);
  expect(restarted).toEqual([true]);
  client.disposeAll();
});

test("in the middle of work only the command that never reached idle counts as unfinished", async () => {
  const { ShardClient, OwnedResidentLedger } = shardClientTestDependenciesV1();
  const budget = { fuel: 1000, wallMs: 4, memoryBytes: 1 << 20, uiNodes: 100, mailboxLen: 16, maxEffects: 8, maxPatchBytes: 1 << 16, maxFrames: 8 };
  const run = async (finishLast: boolean): Promise<boolean[]> => {
    const worker = { sent: [] as any[], onmessage: null as ((event: { data: unknown }) => void) | null, onerror: null, onmessageerror: null, postMessage(message: unknown) { this.sent.push(message); }, terminate() {}, deliver(message: unknown) { this.onmessage!({ data: message }); } };
    const unfinished: boolean[] = [];
    const client = new ShardClient({ originalWorkStock: fixtureOriginalWorkStock(), residentLedger: new OwnedResidentLedger({ bytes: 1048576, slots: 4096, owners: 4096, control: { bytes: 65536, slots: 256, owners: 256 } }), shardCount: 1, createWorker: () => worker as any, onActorTerminal: (_actor, _message, lost) => unfinished.push(lost) });
    const settle = async () => { for (let hop = 0; hop < 32; hop++) await Promise.resolve(); };
    const activated = client.activate("captured", "https://fixture.invalid/actor.js", [], budget);
    await settle();
    worker.deliver({ kind: "result", requestId: worker.sent.at(-1).requestId, ok: true, value: undefined });
    await activated;
    const command = async (status: "idle" | "more-work") => {
      const turn = client.turn("captured", [], budget, { bytes: new Uint8Array(1) } as any);
      await settle();
      worker.deliver({ kind: "result", requestId: worker.sent.at(-1).requestId, ok: true, value: { status: { tag: status } } });
      await turn;
    };
    await command("idle");
    if (!finishLast) await command("more-work");
    const failing = client.turn("captured", [], budget).then(() => "resolved", () => "refused");
    await settle();
    const request = worker.sent.at(-1);
    worker.deliver({ kind: "result", requestId: request.requestId, ok: false, error: "trap", terminalActor: { actorId: "captured", activationGeneration: request.activationGeneration } });
    expect(await failing).toBe("refused");
    client.disposeAll();
    return unfinished;
  };
  expect(await run(true)).toEqual([false]);
  expect(await run(false)).toEqual([true]);
});
