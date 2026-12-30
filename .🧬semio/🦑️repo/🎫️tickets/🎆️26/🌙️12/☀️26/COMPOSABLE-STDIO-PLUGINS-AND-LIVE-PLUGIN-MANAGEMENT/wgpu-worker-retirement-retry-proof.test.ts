import { expect, mock, test } from "bun:test";
import { Database } from "bun:sqlite";
import { ActivationRegistry, type PluginPackageDescriptor } from "@semio-tech/framework";
import cases from "./wgpu-worker-retirement-retry.cases.json";
import activeCases from "./wgpu-worker-active-owner.cases.json";
import admissionCases from "./stale-handle-admission.cases.json";
const runtimeUrl = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🧵️shard-and-actor-calls/🟦️.ts", import.meta.url);
const runtime = await import(runtimeUrl.href);
const scope = Object.freeze({});
let registry: ActivationRegistry, remainingFailures = 0, calls = 0;
let closingGate: Promise<void> | undefined;
let invocationGate: Promise<void> | undefined;
mock.module(runtimeUrl.href, () => ({ ...runtime, getActivationRegistry: () => registry, getShardClient: () => scope }));
mock.module(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🔌️plugin-handle/🟦️.ts", import.meta.url).href, () => ({
  buildPluginHandle: ({ pluginId, actorIdByInstance, closingInstances }: { pluginId: string; actorIdByInstance: Map<number, string>; closingInstances: Set<number> }) => ({
    handle: {
      pluginId,
      async createApp() { actorIdByInstance.set(7, "fixture#7"); return 7; },
      async destroyApp(instance: number) {
        actorIdByInstance.delete(instance);
        closingInstances.add(instance);
        await closingGate;
        closingInstances.delete(instance);
      },
      async invoke() { await invocationGate; return new Uint8Array(); },
      async dispose() {
        calls++;
        if (remainingFailures > 0) { remainingFailures--; throw new Error("fixture actor retirement failure"); }
      },
    },
  }),
}));
const loaderUrl = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🟦️.ts", import.meta.url);
const { preparePluginModule, publishWgpuPluginBatchV1, wgpuPluginHasActiveWorkV1, wgpuPluginReadyV1 } = await import(loaderUrl.href) as typeof import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🟦️.ts");
const { loadedWgpuHandles, contributionManifests } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🎛️contributions-and-effects/🟦️.ts");

test("the WGPU loader retains the exact activation owner when actor retirement fails", async () => {
  const oracle = new Database(":memory:");
  const decisions = oracle.query<{ detached: number; count: number }, [number]>("select not ?1 as detached, 1 + ?1 as count");
  try {
    for (const row of cases) {
      registry = new ActivationRegistry({ shardClient: scope as never, defaultBudget: { fuel: 1, wallMs: 1, memoryBytes: 1, uiNodes: 1, mailboxLen: 1, maxEffects: 1, maxPatchBytes: 1, maxFrames: 1 }, maxResidentActors: 1 });
      remainingFailures = Number(row.failsFirst);
      calls = 0;
      const manifest = { pluginId: "fixture", version: "1.0.0", apps: [], dependencies: [] } as unknown as PluginPackageDescriptor["manifest"];
      const candidate = await preparePluginModule("fixture", "/fixture/old", undefined, { manifest, packageId: "semio:fixture", componentSha256: "a".repeat(64) }, () => []);
      const handle = candidate.publish();
      const entry = registry.manifestFor("fixture");
      expect(wgpuPluginReadyV1(handle)).toBe(true);
      const expected = decisions.get(Number(row.failsFirst));
      expect(Boolean(expected?.detached)).toBe(row.detachAfterFirst);
      if (row.failsFirst) await expect(handle.dispose()).rejects.toThrow("fixture actor retirement failure");
      else await handle.dispose();
      expect(wgpuPluginReadyV1(handle)).toBe(false);
      expect(registry.manifestFor("fixture")).toBe(row.detachAfterFirst ? undefined : entry);
      expect(loadedWgpuHandles.get("fixture")).toBe(row.detachAfterFirst ? undefined : handle);
      expect(contributionManifests.get("fixture")).toBe(row.detachAfterFirst ? undefined : manifest);
      if (row.failsFirst) {
        const alternative = await preparePluginModule("fixture", "/fixture/new", undefined, { manifest, packageId: "semio:fixture", componentSha256: "a".repeat(64) }, () => []);
        expect(() => alternative.publish()).toThrow();
        remainingFailures = 0;
        await handle.dispose();
      }
      expect(registry.manifestFor("fixture")).toBeUndefined();
      expect(loadedWgpuHandles.has("fixture")).toBe(false);
      expect(contributionManifests.has("fixture")).toBe(false);
      expect(calls).toBe(row.retryCalls);
      expect(calls).toBe(expected?.count);
    }
  } finally { oracle.close(); }
});

test("the WGPU loader protects current Store work and wakes after it settles", async () => {
  const oracle = new Database(":memory:");
  const decide = oracle.query<{ active: number }, [number, number, number]>("select (?1 + ?2 + ?3) > 0 as active");
  registry = new ActivationRegistry({ shardClient: scope as never, defaultBudget: { fuel: 1, wallMs: 1, memoryBytes: 1, uiNodes: 1, mailboxLen: 1, maxEffects: 1, maxPatchBytes: 1, maxFrames: 1 }, maxResidentActors: 1 });
  const close = Promise.withResolvers<void>();
  const invoke = Promise.withResolvers<void>();
  closingGate = close.promise;
  invocationGate = invoke.promise;
  let wakes = 0;
  const manifest = { pluginId: "fixture", version: "1.0.0", apps: [], dependencies: [] } as unknown as PluginPackageDescriptor["manifest"];
  try {
    const candidate = await preparePluginModule("fixture", "/fixture/work", undefined, { manifest, packageId: "semio:fixture", componentSha256: "a".repeat(64) }, () => [], undefined, () => { wakes++; });
    const handle = candidate.publish();
    const check = (index: number) => {
      const { instances, closing, invocations, protected: protectedOwner } = activeCases[index]!;
      expect(Boolean(decide.get(instances, closing, invocations)!.active)).toBe(protectedOwner);
      expect(wgpuPluginHasActiveWorkV1(handle)).toBe(protectedOwner);
    };
    check(0);
    const instance = await handle.createApp("fixture");
    check(1);
    const retirement = handle.destroyApp(instance);
    check(2);
    close.resolve();
    await retirement;
    const request = handle.invoke("fixture", new Uint8Array());
    check(3);
    invoke.resolve();
    await request;
    check(4);
    expect(wakes).toBe(3);
    await handle.dispose();
  } finally {
    closingGate = undefined;
    invocationGate = undefined;
    oracle.close();
  }
});

test("the WGPU predecessor refuses new work before its disposal begins", async () => {
  const oracle = new Database(":memory:");
  const decision = oracle.query("SELECT ?1 = 'predecessor' AS permitted");
  registry = new ActivationRegistry({ shardClient: scope as never, defaultBudget: { fuel: 1, wallMs: 1, memoryBytes: 1, uiNodes: 1, mailboxLen: 1, maxEffects: 1, maxPatchBytes: 1, maxFrames: 1 }, maxResidentActors: 1 });
  const manifest = { pluginId: "fixture", version: "1.0.0", apps: [], dependencies: [] } as unknown as PluginPackageDescriptor["manifest"];
  const descriptor = { manifest, packageId: "semio:fixture", componentSha256: "a".repeat(64) };
  const predecessor = (await preparePluginModule("fixture", "/fixture/old", undefined, descriptor, () => [])).publish();
  const successor = await preparePluginModule("fixture", "/fixture/new", undefined, descriptor, () => []);
  const check = async (phase: string, handle = predecessor) => {
    const row = admissionCases.find(row => row.phase === phase)!;
    expect(decision.get(row.registration)).toEqual({ permitted: Number(row.permitted) });
    expect(wgpuPluginReadyV1(handle)).toBe(row.permitted);
    if (row.permitted) {
      await handle.destroyApp(await handle.createApp("fixture"));
      await handle.invoke("fixture", new Uint8Array());
    } else {
      await expect(handle.createApp("fixture")).rejects.toThrow("plugin-publication.unavailable");
      await expect(handle.invoke("fixture", new Uint8Array())).rejects.toThrow("plugin-publication.unavailable");
    }
  };
  try {
    await check("before");
    publishWgpuPluginBatchV1([{ candidate: successor, predecessor }]);
    await check("replacement");
    await predecessor.dispose();
    expect(wgpuPluginReadyV1(successor.handle)).toBe(true);
    const unbindForeign = registry.registerManifest({ pluginId: "fixture", moduleUrl: "/fixture/foreign", caps: [] });
    try { await check("foreign", successor.handle); } finally { unbindForeign(); }
  } finally {
    await predecessor.dispose();
    await successor.dispose();
    oracle.close();
  }
});
