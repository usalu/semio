/** 🪦️ A dead guest still holds its app instance. The real activation registry frees its actor anyway and activates the successor. */
import { expect, test } from "bun:test";
import { fixtureOriginalWorkStock } from "@semio-tech/framework-actor/retained-turn/bootstrap/testing/fixtures";
import { ActivationRegistry } from "../../../../🎠️kernel/🎛️activation-registry/🟦️.ts";
import { shardClientTestDependenciesV1 } from "../../🟦️.ts";

test("cancelling a trapped actor that holds an instance disposes it, and the program activates again", async () => {
  const { ShardClient, OwnedResidentLedger } = shardClientTestDependenciesV1();
  const budget = { fuel: 1000, wallMs: 4, memoryBytes: 1 << 20, uiNodes: 100, mailboxLen: 16, maxEffects: 8, maxPatchBytes: 1 << 16, maxFrames: 8 };
  const sent: { kind: string; requestId?: string; activationGeneration?: bigint }[] = [];
  const worker = {
    onmessage: null as ((event: { data: unknown }) => void) | null,
    onerror: null,
    onmessageerror: null,
    terminate() {},
    postMessage(message: { kind: string; requestId?: string }) {
      sent.push(message);
      if (message.requestId) queueMicrotask(() => this.onmessage?.({ data: { kind: "result", requestId: message.requestId, ok: true, value: undefined } }));
    },
  };
  let registry!: ActivationRegistry;
  const cancelled: string[] = [];
  const client = new ShardClient({
    originalWorkStock: fixtureOriginalWorkStock(),
    residentLedger: new OwnedResidentLedger({ bytes: 1048576, slots: 4096, owners: 4096, control: { bytes: 65536, slots: 256, owners: 256 } }),
    shardCount: 1,
    createWorker: () => worker,
    onActorDead: (actorId) => {
      registry.cancel(actorId);
      cancelled.push(actorId);
    },
  });
  registry = new ActivationRegistry({ shardClient: client, defaultBudget: budget, fetchAssets: async () => [], autoStartMetricsPublisher: false });
  registry.registerManifest({ pluginId: "bim", moduleUrl: "https://fixture.invalid/bim.js", caps: [] });
  await registry.activate("bim", "bim#1", "manual");
  const lease = client.captureInstanceLifecycle("bim#1", 7);
  const activation = sent.find((message) => message.kind === "activate")!;

  worker.onmessage!({ data: { kind: "trap", actorId: "bim#1", activationGeneration: activation.activationGeneration, message: "unreachable" } });

  expect(cancelled).toEqual(["bim#1"]);
  expect(sent.at(-1)?.kind).toBe("dispose");
  expect(registry.isResident("bim#1")).toBe(false);
  expect(lease.progress()).toEqual({ kind: "blocked", failure: "guest-dead" });
  await registry.activate("bim", "bim#1", "manual");
  expect(registry.isResident("bim#1")).toBe(true);
  client.disposeAll();
});
