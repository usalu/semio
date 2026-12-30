import assert from "node:assert/strict";
import { mock } from "bun:test";
import { Database } from "bun:sqlite";
import { fileURLToPath } from "node:url";
import { ActivationRegistry } from "@semio-tech/framework";
import { fixtureOriginalWorkStock } from "@semio-tech/framework-actor/retained-turn/bootstrap/testing/fixtures";
import { shardClientTestDependenciesV1 } from "@semio-tech/framework/actor/shard-client";
import cases from "./react-plugin-handle-retirement.cases.json" with { type: "json" };
import openingCases from "./wgpu-store-opening.cases.json" with { type: "json" };

const root = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/", import.meta.url);
const { ShardClient, OwnedResidentLedger } = shardClientTestDependenciesV1();
const pluginId = "fixture-extension";
let actorId = "";
let refuseDisposal = true;
let disposals = 0;
let holdNextRequest: ((message: { kind: string; actorId?: string; requestId: string }) => void) | undefined;
const worker = {
  onmessage: null as ((event: { data: unknown }) => void) | null,
  onerror: null,
  onmessageerror: null,
  terminate() {},
  postMessage(message: { kind: string; actorId?: string; requestId?: string }) {
    if (message.kind === "dispose" && refuseDisposal) { refuseDisposal = false; throw Error("transient shard disposal refusal"); }
    if (message.kind === "dispose") disposals++;
    if (message.actorId) actorId = message.actorId;
    if (holdNextRequest && message.requestId) {
      const capture = holdNextRequest;
      holdNextRequest = undefined;
      capture({ ...message, requestId: message.requestId });
      return;
    }
    if (message.requestId) queueMicrotask(() => this.onmessage?.({ data: { kind: "result", requestId: message.requestId, ok: true, value: undefined } }));
  },
};
const client = new ShardClient({ originalWorkStock: fixtureOriginalWorkStock(), residentLedger: new OwnedResidentLedger({ bytes: 1048576, slots: 4096, owners: 4096, control: { bytes: 65536, slots: 256, owners: 256 } }), shardCount: 1, createWorker: () => worker });
const registry = new ActivationRegistry({ shardClient: client, defaultBudget: { fuel: 1000, wallMs: 4, memoryBytes: 1 << 20, uiNodes: 100, mailboxLen: 16, maxEffects: 8, maxPatchBytes: 1 << 16, maxFrames: 8 }, fetchAssets: async () => [], autoStartMetricsPublisher: false });
const singletonPath = fileURLToPath(new URL("🛰️runtime-singletons/🟦️.ts", root));
const singletons = await import(singletonPath);
mock.module(singletonPath, () => ({ ...singletons, getActivationRegistry: () => registry, getShardClient: () => client }));
const fetchBefore = globalThis.fetch;
globalThis.fetch = (async () => Response.json({
  packageId: "semio:" + pluginId,
  manifest: { pluginId, version: "1.0.0", label: "Fixture extension", apps: [], examples: [], dependencies: [] },
})) as typeof fetch;
const db = new Database(":memory:");
try {
  const { preparePluginModule, pluginHandleHasActiveWorkV1, onPluginHandleWorkIdleV1 } = await import(fileURLToPath(new URL("🧩️module-loader/🟦️.ts", root)));
  const prepared = await preparePluginModule(pluginId, "https://fixture.invalid/module.js");
  prepared.publish();
  const observedIdle: boolean[] = [];
  const unsubscribe = onPluginHandleWorkIdleV1(prepared.handle, () => observedIdle.push(!pluginHandleHasActiveWorkV1(prepared.handle)));
  const firstInvocation = prepared.handle.invoke!("fixture", new Uint8Array());
  assert.equal(pluginHandleHasActiveWorkV1(prepared.handle), true);
  await assert.rejects(firstInvocation);
  assert.deepEqual(observedIdle, [true]);
  unsubscribe();
  assert(actorId && registry.isResident(actorId), "the real registry owns the request actor");
  const observe = () => ({ published: registry.manifestFor(pluginId) !== undefined, resident: registry.isResident(actorId), disposals });
  db.exec("create table registry (state text primary key, published integer, resident integer, disposals integer); insert into registry values ('refused', 1, 1, 0), ('retired', 0, 0, 1)");
  const check = (phase: keyof typeof cases) => {
    const observed = observe();
    assert.deepEqual(observed, cases[phase]);
    assert(db.query("select state from registry where state = ? and published = ? and resident = ? and disposals = ?").get(phase, Number(observed.published), Number(observed.resident), observed.disposals));
  };
  await assert.rejects(prepared.handle.dispose(), /retirement-failed/u);
  check("refused");
  await assert.rejects(prepared.handle.invoke!("fixture", new Uint8Array()), /closed/u);
  const retry = prepared.handle.dispose();
  assert.equal(prepared.handle.dispose(), retry);
  await retry;
  check("retired");
  await prepared.handle.dispose();
  check("retired");

  const previous = await preparePluginModule(pluginId, "https://fixture.invalid/previous.js");
  previous.publish();
  await assert.rejects(previous.handle.invoke!("fixture", new Uint8Array()));
  const retiringActor = actorId;
  assert(registry.isResident(retiringActor));
  const successor = await preparePluginModule(pluginId, "https://fixture.invalid/successor.js");
  successor.publish();
  const successorOwner = registry.manifestFor(pluginId);
  assert.equal(successorOwner?.moduleUrl, "https://fixture.invalid/successor.js");
  await assert.rejects(previous.handle.createApp("fixture-app"), /plugin-handle.unpublished/u);
  await assert.rejects(previous.handle.invoke!("fixture", new Uint8Array()), /plugin-handle.unpublished/u);
  refuseDisposal = true;
  await assert.rejects(previous.handle.dispose(), /retirement-failed/u);
  assert(registry.isResident(retiringActor));
  const deadline = performance.now() + 2000;
  while (registry.isResident(retiringActor) && performance.now() < deadline) await Bun.sleep(15);
  assert.equal(registry.isResident(retiringActor), false);
  assert.equal(disposals, 2);
  assert.equal(registry.manifestFor(pluginId), successorOwner);
  await successor.handle.dispose();
  const opened = await preparePluginModule(pluginId, "https://fixture.invalid/opening.js");
  opened.publish();
  const request = new Promise<{requestId:string}>(resolve=>{holdNextRequest=resolve});
  const observedOpeningIdle: boolean[] = [];
  const detachOpeningIdle = onPluginHandleWorkIdleV1(opened.handle, () => observedOpeningIdle.push(!pluginHandleHasActiveWorkV1(opened.handle)));
  const opening = opened.handle.createApp("fixture-app");
  const failedOpening = assert.rejects(opening, /fixture opening refusal/u);
  const activeDuring = pluginHandleHasActiveWorkV1(opened.handle);
  assert.equal(activeDuring, true, "an application opening protects its exact plugin handle");
  const pendingRequest = await Promise.race([request, failedOpening.then(() => { throw Error("opening refused before worker admission"); })]);
  assert.equal(pluginHandleHasActiveWorkV1(opened.handle), true);
  worker.onmessage?.({ data: { kind: "result", requestId: pendingRequest.requestId, ok: false, error: "fixture opening refusal" } });
  await failedOpening;
  const activeAfter = pluginHandleHasActiveWorkV1(opened.handle);
  const oracle = db.query("SELECT json_extract(value, '$.active') AS active FROM json_each(?) ORDER BY key");
  assert.deepEqual(oracle.all(JSON.stringify(openingCases)), [{ active: Number(activeDuring) }, { active: Number(activeAfter) }]);
  assert.deepEqual(observedOpeningIdle, [true]);
  detachOpeningIdle();
  await opened.handle.dispose();
  console.log("The real React handle protected an opening application, woke after cleanup, and retried retirement without releasing a successor");
} finally {
  globalThis.fetch = fetchBefore;
  client.disposeAll();
  db.close();
}
