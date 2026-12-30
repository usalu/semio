/** 🧊️ Overlapping activations of one core and grant should share its first compilation across shards. */
import { expect, test } from "bun:test";
import { join } from "node:path";
import { fixtureOriginalWorkStock } from "@semio-tech/framework-actor/retained-turn/bootstrap/testing/fixtures";
import law from "./cold-core-singleflight.json";

test("reproduces duplicate pending core compilation across cold shards", async () => {
  const base = join(process.cwd(), "🧰️framework/🔨️modules/🎭️actor/📮️shard-client");
  const { shardClientTestDependenciesV1 } = await import(join(base, "🟦️.ts"));
  const { ShardCoreModules } = await import(join(base, "🧊️core-modules/🟦️.ts"));
  const { ShardClient, OwnedResidentLedger } = shardClientTestDependenciesV1();
  const bytes = Uint8Array.from(law.moduleHex.match(/../gu)!.map(pair => Number.parseInt(pair, 16)));
  const gate = Promise.withResolvers<void>(); let compiles = 0;
  const workers: ReturnType<typeof worker>[] = [];
  function worker() {
    const modules = new ShardCoreModules(async () => { compiles++; await gate.promise; return WebAssembly.compile(bytes); });
    const result = { onmessage: null as ((event: { data: unknown }) => void) | null, onerror: null, onmessageerror: null,
      postMessage(message: any) {
        if (message.kind !== "activate") return;
        const seed = message.coreModules.find((row: readonly [string, WebAssembly.Module]) => row[0] === law.coreUrl)?.[1];
        void modules.acquire(String(message.activationGeneration), law.coreUrl, seed, message.memoryBytes).then((module: WebAssembly.Module) => {
          result.onmessage!({ data: { kind: "core-module", actorId: message.actorId, activationGeneration: message.activationGeneration, url: law.coreUrl, module } });
          result.onmessage!({ data: { kind: "result", requestId: message.requestId, ok: true, value: undefined } });
        });
      }, terminate() {} };
    return result;
  }
  const client = new ShardClient({ originalWorkStock: fixtureOriginalWorkStock(), residentLedger: new OwnedResidentLedger({ bytes: 1048576, slots: 4096, owners: 4096, control: { bytes: 65536, slots: 256, owners: 256 } }), shardCount: 4,
    createWorker: () => { const next = worker(); workers.push(next); return next as any; } });
  const budget = { fuel: 1000, wallMs: 4, memoryBytes: law.grantBytes, uiNodes: 100, mailboxLen: 16, maxEffects: 8, maxPatchBytes: 1 << 16, maxFrames: 8 };
  const pending = law.actorIds.map(id => client.activate(id, "https://fixture.invalid/bridge.js", [], budget, [], null, law.grantBytes));
  for (let hop = 0; hop < 64; hop++) await Promise.resolve();
  const actual = compiles;
  gate.resolve(); await Promise.all(pending); client.disposeAll();
  expect(workers).toHaveLength(4);
  expect(actual).toBe(law.observedCompilations);
});
