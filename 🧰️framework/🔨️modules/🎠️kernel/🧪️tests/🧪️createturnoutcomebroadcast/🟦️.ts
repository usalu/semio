/** 🧰️ The kernel children's behaviour suites: the turn outcome broadcast, app router, activation registry, plugin registry, io router and plugin sources. This module is a vitest test file that imports each child and registers its suite; no child imports it back. */
import * as vitest from "vitest";
import { dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { fixtureOriginalWorkStock } from "@semio-tech/framework-actor/retained-turn/bootstrap/testing/fixtures";
import { ShardClient } from "@semio-tech/framework-actor/shard-client";
import { dialectCoordinate } from "@semio-tech/framework-io-schema-ts";
import { OwnedResidentLedger } from "@semio-tech/value-ts/resident";
import { ActivationRegistry, intersectCapabilityGrants } from "../../🎛️activation-registry/🟦️.ts";
import { AppRouter } from "../../🧭️app-router/🟦️.ts";
import { IoEntryGraph, ioIdentify, ioRun } from "../../🚪️io-router/🟦️.ts";
import { DEFAULT_MAX_RESIDENT_ACTORS, residentActorCapFromMemory } from "../../🧯️memory-pressure/🟦️.ts";
import { createBundledPluginSource, createDevPluginSource, createExtensionSource } from "../../🔌️plugin-source/🟦️.ts";
import { expandPluginRegistry } from "../../🗂️plugin-registry/🟦️.ts";
import { RUNTIME_METRICS_PUBLISH_INTERVAL_MS, runtimeMetricsDue } from "../../⏱️runtime-metrics/🟦️.ts";
import { createTurnOutcomeBroadcast } from "../../📡️turn-outcome-broadcast/🟦️.ts";

type Vitest = typeof import("vitest");
type TestSource = { readonly directory: string; readonly url: string };
type IoSchemaTestModule = typeof import("@semio-tech/framework-io-schema-ts");
type ActorTestModule = typeof import("@semio-tech/framework-actor/shard-client");
type ResidentTestModule = typeof import("@semio-tech/value-ts/resident");

async function registerTests1(vitest: Vitest, dependencies: Pick<typeof import("../../📡️turn-outcome-broadcast/🟦️.ts"), "createTurnOutcomeBroadcast">, source: TestSource): Promise<void> {
  const { createTurnOutcomeBroadcast } = dependencies;
  type TurnOutcome = import("../../📡️turn-outcome-broadcast/🟦️.ts").TurnOutcome;

  const { describe, expect, it } = vitest;

  describe("createTurnOutcomeBroadcast", () => {
    it("multicasts one pushed value to EVERY live subscriber, not a shared drain-once FIFO", async () => {
      const broadcast = createTurnOutcomeBroadcast<TurnOutcome>();
      const iteratorA = broadcast.stream[Symbol.asyncIterator]();
      const iteratorB = broadcast.stream[Symbol.asyncIterator]();
      broadcast.push({ instanceId: 1, frames: [] });
      const [stepA, stepB] = await Promise.all([iteratorA.next(), iteratorB.next()]);
      expect(stepA).toEqual({ value: { instanceId: 1, frames: [] }, done: false });
      expect(stepB).toEqual({ value: { instanceId: 1, frames: [] }, done: false });
    });

    it("queues a value pushed before next() is called, and delivers queued values in push order", async () => {
      const broadcast = createTurnOutcomeBroadcast<TurnOutcome>();
      const iterator = broadcast.stream[Symbol.asyncIterator]();
      broadcast.push({ instanceId: 2, frames: [] });
      broadcast.push({ instanceId: 3, frames: [] });
      expect(await iterator.next()).toEqual({ value: { instanceId: 2, frames: [] }, done: false });
      expect(await iterator.next()).toEqual({ value: { instanceId: 3, frames: [] }, done: false });
    });

    it("return() unsubscribes immediately — a later push never reaches a next() called after it", async () => {
      const broadcast = createTurnOutcomeBroadcast<TurnOutcome>();
      const iterator = broadcast.stream[Symbol.asyncIterator]();
      expect(await iterator.return?.()).toEqual({ value: undefined, done: true });
      const pending = iterator.next();
      broadcast.push({ instanceId: 4, frames: [] });
      const raceResult = await Promise.race([pending.then(() => "resolved" as const), Promise.resolve("not-yet" as const)]);
      expect(raceResult).toBe("not-yet");
    });

    it("complete() force-closes every still-live subscriber at once", async () => {
      const broadcast = createTurnOutcomeBroadcast<TurnOutcome>();
      const iteratorA = broadcast.stream[Symbol.asyncIterator]();
      const iteratorB = broadcast.stream[Symbol.asyncIterator]();
      const pendingA = iteratorA.next();
      const pendingB = iteratorB.next();
      broadcast.complete();
      expect(await pendingA).toEqual({ value: undefined, done: true });
      expect(await pendingB).toEqual({ value: undefined, done: true });
    });
  });

}

async function registerTests2(vitest: Vitest, dependencies: Pick<typeof import("@semio-tech/framework-io-schema-ts"), "dialectCoordinate"> & Pick<typeof import("../../🧭️app-router/🟦️.ts"), "AppRouter">, source: TestSource): Promise<void> {
  const { AppRouter, dialectCoordinate } = dependencies;
  type AppRef = import("@semio-tech/framework-manifest/schema").AppRef;
  type AppRole = import("@semio-tech/framework-manifest/schema").AppRole;
  type AppRouterManifest = import("../../🧭️app-router/🟦️.ts").AppRouterManifest;
  type ArtifactDialect = import("@semio-tech/schema-ts/artifact-reference").ArtifactDialect;

  const { describe, expect, it } = vitest;

  describe("AppRouter", () => {
    it("orders a loaded aggregate plugin after the foreign surface owner it depends on", () => {
      const cadDialect = { artifactKind: "s.cad.cad", standard: "1", subset: "*" };
      const aggregate: AppRouterManifest = {
        pluginId: "demonstrator",
        apps: [{ id: "s.cad.cad@1/*#editor", role: "editor", dialect: cadDialect }],
        dependencies: [{ pluginId: "cad" }],
      };
      const owner: AppRouterManifest = {
        pluginId: "cad",
        apps: [{ id: "s.cad.cad@1/*#editor", role: "editor", dialect: cadDialect }],
      };
      const router = AppRouter.build([aggregate, owner]);
      expect(router.ownerPluginId("s.cad.cad")).toBe("cad");
      expect(router.entriesFor(cadDialect, "editor")).toEqual([
        { pluginId: "cad", appId: "s.cad.cad@1/*#editor" },
        { pluginId: "demonstrator", appId: "s.cad.cad@1/*#editor" },
      ]);
      expect(router.pluginFaults()).toEqual([]);
    });

    it("isolates a breaching plugin per the shared fixture instead of failing every route", async () => {
      type Fixture = Readonly<{
        manifests: readonly AppRouterManifest[];
        expectedOwners: readonly { readonly artifactKind: string; readonly pluginId: string }[];
        expectedRoutes: readonly { readonly dialect: ArtifactDialect; readonly role: AppRole; readonly entries: readonly AppRef[] }[];
        expectedFaults: readonly { readonly pluginId: string; readonly code: string; readonly origin: string; readonly severity: string }[];
      }>;
      const { readFile } = await import("node:fs/promises");
      const { join } = await import("node:path");
      const fixture = JSON.parse(await readFile(join(source.directory, "🧪️tests/🧫️fixtures/🧫️app-router-plugin-faults/🔣️.json"), "utf8")) as Fixture;
      const router = AppRouter.build(fixture.manifests);
      for (const owner of fixture.expectedOwners) expect(router.ownerPluginId(owner.artifactKind), owner.artifactKind).toBe(owner.pluginId);
      for (const route of fixture.expectedRoutes) expect(router.entriesFor(route.dialect, route.role), `${dialectCoordinate(route.dialect)}#${route.role}`).toEqual(route.entries);
      expect(router.pluginFaults().map((fault) => ({ pluginId: fault.scope.pluginId, code: fault.code, origin: fault.origin, severity: fault.severity }))).toEqual(
        fixture.expectedFaults.map((fault) => ({ pluginId: fault.pluginId, code: fault.code, origin: fault.origin, severity: fault.severity })),
      );
      for (const fault of fixture.expectedFaults) expect(router.faultFor(fault.pluginId)?.code, fault.pluginId).toBe(fault.code);
      expect(router.faultFor("cad")).toBeUndefined();
    });
  });

}

async function registerTests3(vitest: Vitest, dependencies: Pick<typeof import("@semio-tech/value-ts/resident"), "OwnedResidentLedger"> & Pick<typeof import("@semio-tech/framework-actor/shard-client"), "ShardClient"> & Pick<typeof import("../../🎛️activation-registry/🟦️.ts"), "ActivationRegistry" | "intersectCapabilityGrants"> & Pick<typeof import("../../🧯️memory-pressure/🟦️.ts"), "DEFAULT_MAX_RESIDENT_ACTORS" | "residentActorCapFromMemory"> & Pick<typeof import("../../⏱️runtime-metrics/🟦️.ts"), "RUNTIME_METRICS_PUBLISH_INTERVAL_MS" | "runtimeMetricsDue">, source: TestSource): Promise<void> {
  const { ActivationRegistry, DEFAULT_MAX_RESIDENT_ACTORS, OwnedResidentLedger, RUNTIME_METRICS_PUBLISH_INTERVAL_MS, ShardClient, intersectCapabilityGrants, residentActorCapFromMemory, runtimeMetricsDue } = dependencies;
  type MemoryProbe = import("../../🧯️memory-pressure/🟦️.ts").MemoryProbe;
  type PluginCatalog = import("../../📚️plugin-catalog/🟦️.ts").PluginCatalog;
  type RuntimeMetricsSnapshot = import("../../⏱️runtime-metrics/🟦️.ts").RuntimeMetricsSnapshot;
  type ActivationRegistry = import("../../🎛️activation-registry/🟦️.ts").ActivationRegistry;
  type ShardBudget = import("@semio-tech/framework-actor/shard-client").ShardBudget;
  type ShardCapabilityGrant = import("@semio-tech/framework-actor/shard-client").ShardCapabilityGrant;
  type ShardClient = import("@semio-tech/framework-actor/shard-client").ShardClient;
  type OwnedResidentLedger = import("@semio-tech/value-ts/resident").OwnedResidentLedger;

  const { describe, expect, it, vi } = vitest;

  const BUDGET_FIXTURE: ShardBudget = { fuel: 1000, wallMs: 4, memoryBytes: 1 << 20, uiNodes: 100, mailboxLen: 16, maxEffects: 8, maxPatchBytes: 1 << 16, maxFrames: 8 };

  /** 🧪️ A `ShardWorkerLike` that immediately auto-replies success to every request-bearing message —
   * enough for `ActivationRegistry.activate`/`suspend` to resolve without hand-delivering replies
   * (unlike `shard-client.ts`'s own `FakeShardWorker`, which is deliberately manual for THAT file's
   * out-of-order-reply tests; this region only needs "the round trip completes"). Factored out (web-
   * activation) so tests that need their own `ShardClient` construction (custom `onShardLost`/
   * `exclusiveShardCount`, not just the one-liner {@link fakeShardClient} covers) can reuse it too. */
  function createAutoReplyWorker(): { postMessage: (message: unknown) => void; terminate: () => void; onmessage: ((event: { readonly data: unknown }) => void) | null; onerror: ((event: unknown) => void) | null } {
    const worker: { postMessage: (message: unknown) => void; terminate: () => void; onmessage: ((event: { readonly data: unknown }) => void) | null; onerror: ((event: unknown) => void) | null } = {
      postMessage: (message) => {
        const requestId = (message as { readonly requestId?: string }).requestId;
        if (requestId) queueMicrotask(() => worker.onmessage?.({ data: { kind: "result", requestId, ok: true, value: undefined } }));
      },
      terminate: () => {},
      onmessage: null,
      onerror: null,
    };
    return worker;
  }

  function fakeShardClient(shardCount = 1): ShardClient {
    return new ShardClient({ originalWorkStock: fixtureOriginalWorkStock(), residentLedger: fixtureResidentLedger(), shardCount, createWorker: () => createAutoReplyWorker() });
  }

  function fixtureResidentLedger(): OwnedResidentLedger { return new OwnedResidentLedger({ bytes: 1048576, slots: 4096, owners: 4096, control: { bytes: 65536, slots: 256, owners: 256 } }); }

  /** ⏱️ Advances `n` real microtask ticks with no real timer/sleep involved — enough hops for a
   * `TurnScheduler` pump + a fake-worker's `queueMicrotask` reply + this registry's own
   * `runQueuedTurn` await chain to settle deterministically. */
  async function flushMicrotasks(n = 10): Promise<void> {
    for (let i = 0; i < n; i += 1) await Promise.resolve();
  }

  describe("ActivationRegistry.runtimeMetricsActorRows / runtimeMetricsSnapshot", () => {
    it("rows cover both resident and suspended actors, never activated-and-forgotten ones", async () => {
      const shardClient = fakeShardClient();
      const registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, now: () => 500, fetchAssets: async () => [] });
      registry.registerManifest({ pluginId: "p1", moduleUrl: "https://x/p1.js", caps: [] });
      await registry.activate("p1", "actor-1", "manual");

      const rows = registry.runtimeMetricsActorRows();
      expect(rows).toEqual([{ actorId: "actor-1", pluginId: "p1", resident: true, shard: 0 }]);

      await registry.suspend("actor-1");
      const afterSuspend = registry.runtimeMetricsActorRows();
      expect(afterSuspend).toEqual([{ actorId: "actor-1", pluginId: "p1", resident: false, shard: null }]);
    });

    it("snapshot combines actor rows with ShardClient.shardMetricsSamples at the given clock reading", async () => {
      const shardClient = fakeShardClient();
      const registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, now: () => 999, fetchAssets: async () => [] });
      registry.registerManifest({ pluginId: "p1", moduleUrl: "https://x/p1.js", caps: [] });
      await registry.activate("p1", "actor-1", "manual");

      const snapshot = registry.runtimeMetricsSnapshot(1_000);
      expect(snapshot.sampledAtMs).toBe(1_000);
      expect(snapshot.actors).toHaveLength(1);
      expect(snapshot.shards).toEqual(shardClient.shardMetricsSamples(1_000));
    });
  });

  describe("runtimeMetricsDue", () => {
    it("gates at the 500ms / 2Hz interval, always due on the first call", () => {
      expect(runtimeMetricsDue(null, 0)).toBe(true);
      expect(runtimeMetricsDue(1_000, 1_200)).toBe(false);
      expect(runtimeMetricsDue(1_000, 1_500)).toBe(true);
    });
  });

  describe("ActivationRegistry.startRuntimeMetricsPublisher", () => {
    it("calls the sink with the os.runtime.metrics topic at the 2Hz interval, and stop() cancels it", () => {
      vi.useFakeTimers();
      try {
        const shardClient = fakeShardClient();
        const registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, fetchAssets: async () => [] });
        const calls: Array<{ readonly topic: string; readonly snapshot: RuntimeMetricsSnapshot }> = [];
        const stop = registry.startRuntimeMetricsPublisher((topic, snapshot) => calls.push({ topic, snapshot }));

        vi.advanceTimersByTime(RUNTIME_METRICS_PUBLISH_INTERVAL_MS);
        expect(calls).toHaveLength(1);
        expect(calls[0]!.topic).toBe("os.runtime.metrics");

        vi.advanceTimersByTime(RUNTIME_METRICS_PUBLISH_INTERVAL_MS);
        expect(calls).toHaveLength(2);

        stop();
        vi.advanceTimersByTime(RUNTIME_METRICS_PUBLISH_INTERVAL_MS * 3);
        expect(calls).toHaveLength(2);
      } finally {
        vi.useRealTimers();
      }
    });
  });

  describe("ActivationRegistry.cancel", () => {
    it("disposes the worker-side instance and forgets the actor entirely — resume() afterward throws unknown actor", async () => {
      const shardClient = fakeShardClient();
      const registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, fetchAssets: async () => [] });
      registry.registerManifest({ pluginId: "p1", moduleUrl: "https://x/p1.js", caps: [] });
      await registry.activate("p1", "actor-1", "manual");
      expect(registry.isResident("actor-1")).toBe(true);

      registry.cancel("actor-1");

      expect(registry.isResident("actor-1")).toBe(false);
      expect(registry.runtimeMetricsActorRows()).toEqual([]);
      expect(shardClient.shardIndexFor("actor-1")).toBeUndefined();
      await expect(registry.resume("actor-1")).rejects.toThrow(/unknown actor/);
    });

    it("is a no-op for an actor this registry never activated", () => {
      const shardClient = fakeShardClient();
      const registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, fetchAssets: async () => [] });
      expect(() => registry.cancel("ghost")).not.toThrow();
    });

    it("cancelling a suspended (non-resident but still tracked) actor still forgets it", async () => {
      const shardClient = fakeShardClient();
      const registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, fetchAssets: async () => [] });
      registry.registerManifest({ pluginId: "p1", moduleUrl: "https://x/p1.js", caps: [] });
      await registry.activate("p1", "actor-1", "manual");
      await registry.suspend("actor-1");
      expect(registry.runtimeMetricsActorRows()).toEqual([{ actorId: "actor-1", pluginId: "p1", resident: false, shard: null }]);

      registry.cancel("actor-1");
      expect(registry.runtimeMetricsActorRows()).toEqual([]);
    });
  });

  /** 📚️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (terra-extension-activation): a minimal `PluginCatalog`
   * with ONE plugin (`p1`) and ONE extension (`p1-ext`) whose `dependsOn: ["p1"]` names it as the
   * parent — exactly the shape `registerCatalog`'s own `extensionsByParent` index groups by. */
  function catalogWithOneExtension(): PluginCatalog {
    return {
      plugins: [{ pluginId: "p1", wasmOut: "p1.wasm", role: "plugin", contributes: [], consumes: [] }],
      extensions: [{ pluginId: "p1-ext", wasmOut: "p1-ext.wasm", role: "extension", contributes: [], consumes: [], dependsOn: ["p1"] }],
      hosts: [],
      playgrounds: [],
      moduleUrl: (pluginId) => `https://x/${pluginId}/🌉️bridge.js`,
      extensionModuleUrl: (pluginId) => `https://x/ext/${pluginId}/🌉️bridge.js`,
    };
  }

  describe("intersectCapabilityGrants", () => {
    it("keeps only requested grants the parent's own granted set also carries, matched by id", () => {
      const grant = (id: string): ShardCapabilityGrant => ({ id, token: "t", scope: "s", expiresMs: null });
      const granted = [grant("fs.read"), grant("net.fetch")];
      const requested = [grant("fs.read"), grant("fs.admin")];
      expect(intersectCapabilityGrants(granted, requested).map((g) => g.id)).toEqual(["fs.read"]);
    });

    it("is empty when the parent holds nothing, never escalates an ungranted request", () => {
      const grant = (id: string): ShardCapabilityGrant => ({ id, token: "t", scope: "s", expiresMs: null });
      expect(intersectCapabilityGrants([], [grant("fs.admin")])).toEqual([]);
    });
  });

  describe("ActivationRegistry extension cascade (registerCatalog)", () => {
    it("activate() cascades to every registered extension of the plugin, under a deterministic child actorId", async () => {
      const shardClient = fakeShardClient();
      const registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, fetchAssets: async () => [] });
      registry.registerCatalog(catalogWithOneExtension());

      await registry.activate("p1", "actor-1", "manual");

      expect(registry.isResident("actor-1")).toBe(true);
      expect(registry.isResident("actor-1::p1-ext")).toBe(true);
      const rows = registry.runtimeMetricsActorRows();
      expect(rows).toContainEqual({ actorId: "actor-1", pluginId: "p1", resident: true, shard: 0 });
      expect(rows).toContainEqual({ actorId: "actor-1::p1-ext", pluginId: "p1-ext", resident: true, shard: 0 });
    });

    it("registerExtension() cascades a program outside the build-time catalog exactly like a catalog extension, once per pair", async () => {
      const shardClient = fakeShardClient();
      const registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, fetchAssets: async () => [] });
      const parent = `p1@${"a".repeat(64)}`, extension = `p1-ext@${"a".repeat(64)}`;
      registry.registerManifest({ pluginId: parent, moduleUrl: "https://x/_semio/plugin-modules/g/b/p1/🌉️bridge.js", caps: [], manifestPluginId: "p1" });
      registry.registerManifest({ pluginId: extension, moduleUrl: "https://x/_semio/plugin-modules/g/c/p1-ext/🌉️bridge.js", caps: [], manifestPluginId: "p1-ext" });
      registry.registerExtension(parent, extension);
      registry.registerExtension(parent, extension);

      await registry.activate(parent, "actor-1", "manual");

      expect(registry.runtimeMetricsActorRows().map((row) => [row.actorId, row.pluginId]).sort()).toEqual([["actor-1", parent], [`actor-1::${extension}`, extension]]);
      expect(registry.manifestFor(parent)?.manifestPluginId).toBe("p1");
    });

    it("a plugin with no registered extensions activates with no cascade side effects", async () => {
      const shardClient = fakeShardClient();
      const registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, fetchAssets: async () => [] });
      registry.registerManifest({ pluginId: "p1", moduleUrl: "https://x/p1.js", caps: [] });

      await registry.activate("p1", "actor-1", "manual");

      expect(registry.runtimeMetricsActorRows()).toEqual([{ actorId: "actor-1", pluginId: "p1", resident: true, shard: 0 }]);
    });

    it("suspend() cascades leaves-first, resume() cascades parent-first — zero orphans either way", async () => {
      const shardClient = fakeShardClient();
      const registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, fetchAssets: async () => [] });
      registry.registerCatalog(catalogWithOneExtension());
      await registry.activate("p1", "actor-1", "manual");

      await registry.suspend("actor-1");
      expect(registry.isResident("actor-1")).toBe(false);
      expect(registry.isResident("actor-1::p1-ext")).toBe(false);
      expect(registry.runtimeMetricsActorRows().map((r) => r.actorId).sort()).toEqual(["actor-1", "actor-1::p1-ext"]);

      await registry.resume("actor-1");
      expect(registry.isResident("actor-1")).toBe(true);
      expect(registry.isResident("actor-1::p1-ext")).toBe(true);
    });

    describe("law: an extension never exceeds its host's grants on any activation path", () => {
      const grant = (id: string): ShardCapabilityGrant => ({ id, token: "t", scope: "s", expiresMs: null });
      const setup = () => {
        const shardClient = fakeShardClient();
        const activate = vi.spyOn(shardClient, "activate");
        const registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, fetchAssets: async () => [] });
        registry.registerManifest({ pluginId: "host", moduleUrl: "https://x/host.js", caps: [grant("fs.read"), grant("net.fetch")] });
        const grantedTo = (actorId: string): string[] => (activate.mock.calls.find((call) => call[0] === actorId)?.[2] ?? []).map((g) => g.id);
        return { registry, grantedTo };
      };
      const requested = [grant("fs.read"), grant("fs.admin")];

      it("dynamic install (declared host, no cascade index): the request actor holds host ∩ requested", async () => {
        const { registry, grantedTo } = setup();
        registry.registerManifest({ pluginId: "ext", moduleUrl: "https://x/ext.js", caps: requested, host: "host" });
        await registry.activate("ext", "ext#request", "manual");
        expect(grantedTo("ext#request")).toEqual(["fs.read"]);
      });

      it("cascade, resume and a catalog-indexed direct activation all scope identically", async () => {
        const { registry, grantedTo } = setup();
        registry.registerManifest({ pluginId: "ext", moduleUrl: "https://x/ext.js", caps: requested });
        registry.registerExtension("host", "ext");
        await registry.activate("host", "h1", "manual");
        await registry.activate("ext", "ext#request", "manual");
        expect(grantedTo("h1::ext")).toEqual(["fs.read"]);
        expect(grantedTo("ext#request")).toEqual(["fs.read"]);
        await registry.suspend("ext#request");
        await registry.resume("ext#request");
        const resumed = grantedTo("ext#request");
        expect(resumed).toEqual(["fs.read"]);
      });

      it("a host that is unknown, empty or part of a cycle grants nothing; a plain plugin keeps its own", async () => {
        const { registry, grantedTo } = setup();
        registry.registerManifest({ pluginId: "orphan", moduleUrl: "https://x/o.js", caps: requested, host: "missing" });
        registry.registerManifest({ pluginId: "a", moduleUrl: "https://x/a.js", caps: requested, host: "b" });
        registry.registerManifest({ pluginId: "b", moduleUrl: "https://x/b.js", caps: requested, host: "a" });
        for (const id of ["orphan", "a", "b"]) await registry.activate(id, `${id}#1`, "manual");
        await registry.activate("host", "h#1", "manual");
        expect([grantedTo("orphan#1"), grantedTo("a#1"), grantedTo("b#1")]).toEqual([[], [], []]);
        expect(grantedTo("h#1")).toEqual(["fs.read", "net.fetch"]);
      });

      it("nested extensions are capped by the whole chain", async () => {
        const { registry, grantedTo } = setup();
        registry.registerManifest({ pluginId: "mid", moduleUrl: "https://x/m.js", caps: [grant("net.fetch"), grant("fs.read")], host: "host" });
        registry.registerManifest({ pluginId: "leaf", moduleUrl: "https://x/l.js", caps: [grant("net.fetch"), grant("fs.admin")], host: "mid" });
        registry.registerManifest({ pluginId: "weak", moduleUrl: "https://x/w.js", caps: [grant("fs.read")], host: "host" });
        registry.registerManifest({ pluginId: "leaf2", moduleUrl: "https://x/l2.js", caps: [grant("net.fetch"), grant("fs.read")], host: "weak" });
        await registry.activate("leaf", "leaf#1", "manual");
        await registry.activate("leaf2", "leaf2#1", "manual");
        expect(grantedTo("leaf#1")).toEqual(["net.fetch"]);
        expect(grantedTo("leaf2#1")).toEqual(["fs.read"]);
      });
    });

    it("cancel() on the parent takes its extension down too — permanently, zero orphans", async () => {
      const shardClient = fakeShardClient();
      const registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, fetchAssets: async () => [] });
      registry.registerCatalog(catalogWithOneExtension());
      await registry.activate("p1", "actor-1", "manual");

      registry.cancel("actor-1");

      expect(registry.runtimeMetricsActorRows()).toEqual([]);
      await expect(registry.resume("actor-1")).rejects.toThrow(/unknown actor/);
      await expect(registry.resume("actor-1::p1-ext")).rejects.toThrow(/unknown actor/);
    });

    it("scopes an extension's activated caps to the intersection with its parent's own granted set", async () => {
      const shardClient = fakeShardClient();
      const sentCaps = new Map<string, readonly ShardCapabilityGrant[]>();
      const worker = createAutoReplyWorker();
      const originalPostMessage = worker.postMessage;
      worker.postMessage = (message) => {
        const msg = message as { readonly kind?: string; readonly actorId?: string; readonly caps?: readonly ShardCapabilityGrant[] };
        if (msg.kind === "activate" && msg.actorId) sentCaps.set(msg.actorId, msg.caps ?? []);
        originalPostMessage(message);
      };
      const client = new ShardClient({ originalWorkStock: fixtureOriginalWorkStock(), residentLedger: fixtureResidentLedger(), shardCount: 1, createWorker: () => worker });
      const registry = new ActivationRegistry({ shardClient: client, defaultBudget: BUDGET_FIXTURE, fetchAssets: async () => [] });
      registry.registerCatalog(catalogWithOneExtension());
      const grant = (id: string): ShardCapabilityGrant => ({ id, token: "t", scope: "s", expiresMs: null });
      registry.registerManifest({ pluginId: "p1", moduleUrl: "https://x/p1/p1.wasm", caps: [grant("fs.read")] });
      registry.registerManifest({ pluginId: "p1-ext", moduleUrl: "https://x/ext/p1-ext/p1-ext.wasm", caps: [grant("fs.read"), grant("fs.admin")] });

      await registry.activate("p1", "actor-1", "manual");

      expect(sentCaps.get("actor-1::p1-ext")?.map((g) => g.id)).toEqual(["fs.read"]);
    });
  });

  describe("ActivationRegistry.enqueueTurn lane priority", () => {
    it("dispatches turns by lane priority end-to-end through the registry, not enqueue order", async () => {
      const shardClient = fakeShardClient();
      const order: string[] = [];
      const registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, fetchAssets: async () => [], onTurnResult: (actorId) => order.push(actorId) });
      registry.registerManifest({ pluginId: "p1", moduleUrl: "https://x/p1.js", caps: [] });
      await registry.activate("p1", "low", "manual");
      await registry.activate("p1", "high", "manual");
      await registry.activate("p1", "mid", "manual");

      registry.enqueueTurn("low", "Background", []);
      registry.enqueueTurn("high", "Interactive", []);
      registry.enqueueTurn("mid", "UserVisible", []);

      await flushMicrotasks();
      expect(order).toEqual(["high", "mid", "low"]);
    });
  });

  describe("ActivationRegistry.suspend cancels queued turns", () => {
    it("a suspended actor's queued turns are cancelled, never delivered", async () => {
      const shardClient = fakeShardClient();
      const delivered: string[] = [];
      const registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, fetchAssets: async () => [], onTurnResult: () => delivered.push("delivered") });
      registry.registerManifest({ pluginId: "p1", moduleUrl: "https://x/p1.js", caps: [] });
      await registry.activate("p1", "actor-1", "manual");

      registry.enqueueTurn("actor-1", "Interactive", []);
      await registry.suspend("actor-1");

      await flushMicrotasks();
      expect(delivered).toEqual([]);

      await registry.resume("actor-1");
      await flushMicrotasks();
      expect(delivered).toEqual([]);
    });
  });

  describe("ActivationRegistry.handleShardLost / restoreActors", () => {
    it("is a valid ShardClientOptions.onShardLost value", () => {
      let registry!: ActivationRegistry;
      const shardClient = new ShardClient({ originalWorkStock: fixtureOriginalWorkStock(),
        residentLedger: fixtureResidentLedger(),
        shardCount: 1,
        createWorker: () => createAutoReplyWorker(),
        onShardLost: (shardIndex, actorIds) => registry.handleShardLost(shardIndex, actorIds),
      });
      registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, fetchAssets: async () => [] });
      expect(typeof registry.handleShardLost).toBe("function");
    });

    it("restores exactly the actors that were on the lost shard, leaving an actor on a different shard untouched", async () => {
      const shardClient = new ShardClient({ originalWorkStock: fixtureOriginalWorkStock(), residentLedger: fixtureResidentLedger(), shardCount: 2, exclusiveShardCount: 0, createWorker: () => createAutoReplyWorker() });
      const registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, fetchAssets: async () => [] });
      registry.registerManifest({ pluginId: "p1", moduleUrl: "https://x/p1.js", caps: [] });

      await registry.activate("p1", "on-shard-0", "manual");
      await registry.activate("p1", "on-shard-1", "manual");
      expect(shardClient.shardIndexFor("on-shard-0")).toBe(0);
      expect(shardClient.shardIndexFor("on-shard-1")).toBe(1);

      const lostActorIds = shardClient.terminate(0);
      shardClient.rebuild(0);
      expect(lostActorIds).toEqual(["on-shard-0"]);

      await registry.restoreActors(lostActorIds);

      expect(registry.isResident("on-shard-0")).toBe(true);
      expect(registry.isResident("on-shard-1")).toBe(true);
      expect(shardClient.shardIndexFor("on-shard-0")).toBe(0);
    });
  });

  describe("ActivationRegistry restore ordering", () => {
    it("a restored actor does not receive turns that were queued before the restore, but does receive turns queued after", async () => {
      const shardClient = new ShardClient({ originalWorkStock: fixtureOriginalWorkStock(), residentLedger: fixtureResidentLedger(), shardCount: 1, createWorker: () => createAutoReplyWorker() });
      const delivered: string[] = [];
      const registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, fetchAssets: async () => [], onTurnResult: () => delivered.push("delivered") });
      registry.registerManifest({ pluginId: "p1", moduleUrl: "https://x/p1.js", caps: [] });
      await registry.activate("p1", "actor-1", "manual");

      registry.enqueueTurn("actor-1", "Interactive", []);
      const lostActorIds = shardClient.terminate(0);
      shardClient.rebuild(0);

      await registry.restoreActors(lostActorIds);
      await flushMicrotasks();
      expect(delivered).toEqual([]);

      registry.enqueueTurn("actor-1", "Interactive", []);
      await flushMicrotasks();
      expect(delivered).toEqual(["delivered"]);
    });
  });

  describe("residentActorCapFromMemory", () => {
    it("derives the cap from deviceMemoryGiB when present, clamped to [4, 96]", () => {
      expect(residentActorCapFromMemory({ deviceMemoryGiB: 1 })).toBe(6);
      expect(residentActorCapFromMemory({ deviceMemoryGiB: 16 })).toBe(96);
    });

    it("falls back to jsHeapSizeLimitBytes when deviceMemoryGiB is absent", () => {
      expect(residentActorCapFromMemory({ jsHeapSizeLimitBytes: 256 * 1024 * 1024 })).toBe(4);
    });

    it("falls back to the hardcoded constant when neither signal is present", () => {
      expect(residentActorCapFromMemory({})).toBe(DEFAULT_MAX_RESIDENT_ACTORS);
    });
  });

  describe("ActivationRegistry.maxResidentActors derived from an injected memory probe", () => {
    async function activateAndCountResident(memoryProbe: MemoryProbe, activationCount: number): Promise<number> {
      const shardClient = fakeShardClient();
      const registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, fetchAssets: async () => [], memoryProbe });
      registry.registerManifest({ pluginId: "p1", moduleUrl: "https://x/p1.js", caps: [] });
      for (let i = 0; i < activationCount; i += 1) await registry.activate("p1", `actor-${i}`, "manual");
      let resident = 0;
      for (let i = 0; i < activationCount; i += 1) if (registry.isResident(`actor-${i}`)) resident += 1;
      return resident;
    }

    it("a small deviceMemoryGiB reading evicts down to its (small) derived cap", async () => {
      const resident = await activateAndCountResident(() => ({ deviceMemoryGiB: 1 }), 10);
      expect(resident).toBe(residentActorCapFromMemory({ deviceMemoryGiB: 1 }));
      expect(resident).toBeLessThan(10);
    });

    it("a large deviceMemoryGiB reading keeps every one of the same 10 activations resident", async () => {
      const resident = await activateAndCountResident(() => ({ deviceMemoryGiB: 16 }), 10);
      expect(resident).toBe(10);
    });
  });

  describe("ActivationRegistry.metricsBus (autoStartMetricsPublisher)", () => {
    it("publishes os.runtime.metrics as a CustomEvent on metricsBus at the 2Hz interval, driven by the injected clock, and dispose() stops it", () => {
      vi.useFakeTimers();
      try {
        const shardClient = fakeShardClient();
        let simulatedNowMs = 0;
        const registry = new ActivationRegistry({
          shardClient,
          defaultBudget: BUDGET_FIXTURE,
          fetchAssets: async () => [],
          now: () => simulatedNowMs,
          autoStartMetricsPublisher: true,
        });
        const received: RuntimeMetricsSnapshot[] = [];
        registry.metricsBus.addEventListener("os.runtime.metrics", (event) => received.push((event as CustomEvent<RuntimeMetricsSnapshot>).detail));

        simulatedNowMs = RUNTIME_METRICS_PUBLISH_INTERVAL_MS;
        vi.advanceTimersByTime(RUNTIME_METRICS_PUBLISH_INTERVAL_MS);
        expect(received).toHaveLength(1);
        expect(received[0]!.sampledAtMs).toBe(RUNTIME_METRICS_PUBLISH_INTERVAL_MS);

        simulatedNowMs = RUNTIME_METRICS_PUBLISH_INTERVAL_MS * 2;
        vi.advanceTimersByTime(RUNTIME_METRICS_PUBLISH_INTERVAL_MS);
        expect(received).toHaveLength(2);

        registry.dispose();
        vi.advanceTimersByTime(RUNTIME_METRICS_PUBLISH_INTERVAL_MS * 5);
        expect(received).toHaveLength(2);
      } finally {
        vi.useRealTimers();
      }
    });

    it("stays empty (no live interval, no bus traffic) when autoStartMetricsPublisher is left at its default", () => {
      vi.useFakeTimers();
      try {
        const shardClient = fakeShardClient();
        const registry = new ActivationRegistry({ shardClient, defaultBudget: BUDGET_FIXTURE, fetchAssets: async () => [] });
        const received: RuntimeMetricsSnapshot[] = [];
        registry.metricsBus.addEventListener("os.runtime.metrics", (event) => received.push((event as CustomEvent<RuntimeMetricsSnapshot>).detail));
        vi.advanceTimersByTime(RUNTIME_METRICS_PUBLISH_INTERVAL_MS * 10);
        expect(received).toEqual([]);
        registry.dispose();
      } finally {
        vi.useRealTimers();
      }
    });
  });

}

async function registerTests4(vitest: Vitest, dependencies: Pick<typeof import("../../🗂️plugin-registry/🟦️.ts"), "expandPluginRegistry">, source: TestSource): Promise<void> {
  const { expandPluginRegistry } = dependencies;

  const { describe, expect, it } = vitest;
  describe("expandPluginRegistry", () => {
    it("includes transitive dependsOn of primary and consume-matched contributors", () => {
      const plugins = [
        { pluginId: "host-plugin", moduleUrl: "a", consumes: ["ext.tag"], dependencies: [{ pluginId: "core" }] },
        { pluginId: "core", moduleUrl: "b", dependencies: [{ pluginId: "stdio" }] },
        { pluginId: "stdio", moduleUrl: "c" },
        { pluginId: "ext", moduleUrl: "d", contributes: ["ext.tag"], dependencies: [{ pluginId: "flow" }] },
        { pluginId: "flow", moduleUrl: "e", dependencies: [{ pluginId: "stdio" }] },
        { pluginId: "unrelated", moduleUrl: "f" },
      ] as const;
      const expanded = expandPluginRegistry(plugins, "host-plugin", false);
      const ids = new Set(expanded.map((entry) => entry.pluginId));
      expect(ids.has("host-plugin")).toBe(true);
      expect(ids.has("core")).toBe(true);
      expect(ids.has("stdio")).toBe(true);
      expect(ids.has("ext")).toBe(true);
      expect(ids.has("flow")).toBe(true);
      expect(ids.has("unrelated")).toBe(false);
    });
    it("leaves a contributor with activation events and an on-demand edge out of the boot closure", () => {
      const plugins = [
        { pluginId: "host-plugin", moduleUrl: "a", consumes: ["ext.tag"], dependencies: [{ pluginId: "core" }, { pluginId: "lazy-edge", activation: "on-demand" as const }] },
        { pluginId: "core", moduleUrl: "b" },
        { pluginId: "eager", moduleUrl: "c", contributes: ["ext.tag"] },
        { pluginId: "lazy", moduleUrl: "d", contributes: ["ext.tag"], activationEvents: ["on-node-kind:lazy"] },
        { pluginId: "lazy-edge", moduleUrl: "e", activationEvents: ["on-node-kind:edge"] },
      ] as const;
      expect(expandPluginRegistry(plugins, "host-plugin", false).map((entry) => entry.pluginId).sort()).toEqual(["core", "eager", "host-plugin"]);
    });
  });

}

async function registerTests5(vitest: Vitest, dependencies: Pick<typeof import("@semio-tech/framework-io-schema-ts"), "dialectCoordinate"> & Pick<typeof import("../../🚪️io-router/🟦️.ts"), "IoEntryGraph" | "ioIdentify" | "ioRun">, source: TestSource): Promise<void> {
  const { IoEntryGraph, dialectCoordinate, ioIdentify, ioRun } = dependencies;
  type ArtifactDialect = import("@semio-tech/schema-ts/artifact-reference").ArtifactDialect;
  type IoEntryGraphPlugin = import("../../🚪️io-router/🟦️.ts").IoEntryGraphPlugin;

  const { describe, expect, it } = vitest;
  describe("IoEntryGraph", () => {
    const binaryRaw: ArtifactDialect = { artifactKind: "framework.io.binary", standard: "raw", subset: "*" };
    const gif87a: ArtifactDialect = { artifactKind: "s.stdio.gif", standard: "87a", subset: "*" };
    const gif89a: ArtifactDialect = { artifactKind: "s.stdio.gif", standard: "89a", subset: "*" };
    const fixturePlugins: IoEntryGraphPlugin[] = [
      { pluginId: "stdio", entries: [{ from: binaryRaw, into: gif87a, fidelity: "Exact", sniffs: true }] },
      {
        pluginId: "gif",
        entries: [
          { from: gif87a, into: gif89a, fidelity: "Canonical", sniffs: false },
          { from: binaryRaw, into: gif89a, fidelity: "Lossy", sniffs: true },
        ],
      },
    ];

    it("resolves the highest-minimum-fidelity route regardless of registration order", () => {
      const forward = IoEntryGraph.build(fixturePlugins).route(binaryRaw, gif89a);
      const reversed = IoEntryGraph.build([...fixturePlugins].reverse()).route(binaryRaw, gif89a);
      expect(forward).toEqual(reversed);
      expect(forward).toEqual({
        hops: [
          { from: binaryRaw, into: gif87a, fidelity: "Exact", sniffs: true },
          { from: gif87a, into: gif89a, fidelity: "Canonical", sniffs: false },
        ],
        fidelity: "Canonical",
      });
    });

    it("respects maxHops, picking the direct (weaker) shortcut when bounded to 1", () => {
      const route = IoEntryGraph.build(fixturePlugins).route(binaryRaw, gif89a, 1);
      expect(route).toEqual({ hops: [{ from: binaryRaw, into: gif89a, fidelity: "Lossy", sniffs: true }], fidelity: "Lossy" });
    });

    it("leaves out every hop of a plugin that claims an already-owned (from,into) key", () => {
      const graph = IoEntryGraph.build([...fixturePlugins, { pluginId: "intruder", entries: [{ from: gif89a, into: binaryRaw, fidelity: "Exact", sniffs: false }, { from: binaryRaw, into: gif87a, fidelity: "Lossy", sniffs: false }] }]);
      expect(graph.conflicts).toEqual([{ pluginId: "intruder", entry: `${dialectCoordinate(binaryRaw)}->${dialectCoordinate(gif87a)}`, ownerPluginId: "stdio" }]);
      expect(graph.ownerOf(gif89a, binaryRaw)).toBeUndefined();
      expect(graph.ownerOf(binaryRaw, gif87a)).toBe("stdio");
    });

    it("ownerOf reports the registering plugin", () => {
      const graph = IoEntryGraph.build(fixturePlugins);
      expect(graph.ownerOf(binaryRaw, gif87a)).toBe("stdio");
      expect(graph.ownerOf(gif87a, gif89a)).toBe("gif");
      expect(graph.ownerOf(gif89a, binaryRaw)).toBeUndefined();
    });

    it("carrierEntries returns only the sniff-declaring hops whose from is the given carrier", () => {
      const graph = IoEntryGraph.build(fixturePlugins);
      const entries = graph.carrierEntries(binaryRaw);
      expect(entries.map((entry) => ({ into: entry.into, pluginId: entry.pluginId }))).toEqual([
        { into: gif87a, pluginId: "stdio" },
        { into: gif89a, pluginId: "gif" },
      ]);
    });

    it("ioRun executes the whole route hop by hop, feeding each hop's output to the next", async () => {
      const graph = IoEntryGraph.build(fixturePlugins);
      const calls: string[] = [];
      const result = await ioRun(graph, "norm", binaryRaw, gif89a, new Uint8Array([1]), (pluginId, from, into, payload) => {
        calls.push(`${pluginId}:${dialectCoordinate(from)}->${dialectCoordinate(into)}`);
        return new Uint8Array([...payload, payload.length]);
      });
      expect(calls).toEqual(["stdio:framework.io.binary@raw/*->s.stdio.gif@87a/*", "gif:s.stdio.gif@87a/*->s.stdio.gif@89a/*"]);
      expect(Array.from(result)).toEqual([1, 1, 2]);
    });

    it("ioRun refuses the WHOLE route (no partial execution) when the calling plugin owns any hop", async () => {
      const graph = IoEntryGraph.build(fixturePlugins);
      let ran = false;
      await expect(
        ioRun(graph, "gif", binaryRaw, gif89a, new Uint8Array(), () => {
          ran = true;
          return new Uint8Array();
        }),
      ).rejects.toThrow(/refused/);
      expect(ran).toBe(false);
    });

    it("ioIdentify fans sniffHop out across carrier entries, skipping the calling plugin's own, sorted by confidence then coordinate", async () => {
      const graph = IoEntryGraph.build(fixturePlugins);
      const results = await ioIdentify(graph, "norm", binaryRaw, new Uint8Array(), (pluginId) => (pluginId === "stdio" ? 3 : 1));
      expect(results).toEqual([
        [gif87a, "High"],
        [gif89a, "Low"],
      ]);
    });

    it("ioIdentify skips the calling plugin's own carrier entries", async () => {
      const graph = IoEntryGraph.build(fixturePlugins);
      const results = await ioIdentify(graph, "stdio", binaryRaw, new Uint8Array(), () => 3);
      expect(results).toEqual([[gif89a, "High"]]);
    });
  });

}

async function registerTests6(vitest: Vitest, dependencies: Pick<typeof import("../../🔌️plugin-source/🟦️.ts"), "createBundledPluginSource" | "createDevPluginSource" | "createExtensionSource">, source: TestSource): Promise<void> {
  const { createBundledPluginSource, createDevPluginSource, createExtensionSource } = dependencies;
  type PluginCatalog = import("../../📚️plugin-catalog/🟦️.ts").PluginCatalog;
  type PluginSourceEvent = import("../../🔌️plugin-source/🟦️.ts").PluginSourceEvent;

  const { describe, expect, it, vi } = vitest;

  /** 📡️ A recording {@link import("../../🔌️plugin-source/🟦️.ts").PluginSourceWatch}: every open is one stream the test can push events into
   * and whose unsubscribe it can observe — the shape the `s` shell gives each source (one stream-channel route per watch). */
  const recordingWatch = () => {
    const streams: { readonly listener: (event: unknown) => void; closed: boolean }[] = [];
    const watch = (listener: (event: unknown) => void): (() => void) => {
      const stream = { listener, closed: false };
      streams.push(stream);
      return () => {
        stream.closed = true;
      };
    };
    return { watch, streams };
  };

  const registry = [{ pluginId: "alpha", moduleUrl: "/plugins/alpha.js" }] as const;
  const extensionCatalog: PluginCatalog = {
    plugins: [],
    extensions: [{ pluginId: "ext-alpha", wasmOut: "", role: "extension", contributes: [], consumes: [] }],
    hosts: [],
    playgrounds: [],
    moduleUrl: (pluginId: string) => `/plugins/${pluginId}.js`,
    extensionModuleUrl: (pluginId: string) => `/extensions/${pluginId}.js`,
  };

  describe("plugin source watch streams", () => {
    it("opens one stream per subscription through its owner's watch and closes it on unsubscribe", () => {
      const { watch, streams } = recordingWatch();
      const source = createDevPluginSource(registry, watch);
      const unsubscribeA = source.subscribe(() => {});
      const unsubscribeB = source.subscribe(() => {});
      expect(streams).toHaveLength(2);
      unsubscribeA();
      expect(streams.map((stream) => stream.closed)).toEqual([true, false]);
      unsubscribeB();
      expect(streams.map((stream) => stream.closed)).toEqual([true, true]);
    });

    it("delivers every availability event of its stream, snapshots included, in order", () => {
      const { watch, streams } = recordingWatch();
      const seen: PluginSourceEvent[] = [];
      const unsubscribe = createDevPluginSource(registry, watch).subscribe((event) => seen.push(event));
      streams[0]!.listener({ kind: "snapshot", plugins: [{ pluginId: "alpha", rebuiltAt: 7 }] });
      streams[0]!.listener({ kind: "built", pluginId: "alpha", rebuiltAt: 11 });
      streams[0]!.listener({ kind: "snapshot", plugins: [{ pluginId: "alpha", rebuiltAt: 11 }] });
      expect(seen).toEqual([
        { kind: "snapshot", plugins: [{ pluginId: "alpha", rebuiltAt: 7 }] },
        { kind: "built", pluginId: "alpha", rebuiltAt: 11 },
        { kind: "snapshot", plugins: [{ pluginId: "alpha", rebuiltAt: 11 }] },
      ]);
      unsubscribe();
    });

    it("refuses an event that is not an availability event with one warning and keeps the stream", () => {
      const { watch, streams } = recordingWatch();
      const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
      const seen: PluginSourceEvent[] = [];
      const unsubscribe = createDevPluginSource(registry, watch).subscribe((event) => seen.push(event));
      streams[0]!.listener("changed");
      streams[0]!.listener({ kind: "built", pluginId: "alpha" });
      streams[0]!.listener({ kind: "built", pluginId: "alpha", rebuiltAt: 13 });
      expect(warn).toHaveBeenCalledTimes(2);
      expect(seen).toEqual([{ kind: "built", pluginId: "alpha", rebuiltAt: 13 }]);
      warn.mockRestore();
      unsubscribe();
    });

    it("normalizes extension install events per listener; an uninstall falls back to the catalog module or removes what the catalog lacks", () => {
      const { watch, streams } = recordingWatch();
      const seenA: PluginSourceEvent[] = [];
      const seenB: PluginSourceEvent[] = [];
      const source = createExtensionSource(extensionCatalog, watch);
      const unsubscribeA = source.subscribe((event) => seenA.push(event));
      const unsubscribeB = source.subscribe((event) => seenB.push(event));
      const epoch = "a".repeat(32);
      for (const stream of streams) stream.listener({ kind: "snapshot", epoch, revision: 1, extensions: [{ extensionId: "ext-alpha", installedAt: 3, moduleUrl: "/installed/alpha.js", tags: [], dependencies: [] }] });
      for (const stream of streams) stream.listener({ kind: "snapshot", epoch, revision: 2, extensions: [{ extensionId: "ext-alpha", installedAt: 4, moduleUrl: "/installed/alpha.js", tags: [], dependencies: [] }] });
      for (const stream of streams) stream.listener({ kind: "snapshot", epoch, revision: 3, extensions: [] });
      for (const stream of streams) stream.listener({ kind: "snapshot", epoch, revision: 4, extensions: [{ extensionId: "ext-beta", installedAt: 5, moduleUrl: "/installed/beta.js", tags: [], dependencies: [] }] });
      for (const stream of streams) stream.listener({ kind: "snapshot", epoch, revision: 5, extensions: [] });
      const expected: PluginSourceEvent[] = [
        { kind: "snapshot", plugins: [{ pluginId: "ext-alpha", rebuiltAt: 3, moduleUrl: "/installed/alpha.js" }] },
        { kind: "built", pluginId: "ext-alpha", rebuiltAt: 4, moduleUrl: "/installed/alpha.js" },
        { kind: "built", pluginId: "ext-alpha", rebuiltAt: expect.any(Number), moduleUrl: "/extensions/ext-alpha.js" },
        { kind: "built", pluginId: "ext-beta", rebuiltAt: 5, moduleUrl: "/installed/beta.js" },
        { kind: "removed", pluginId: "ext-beta" },
      ];
      expect(seenA).toEqual(expected);
      expect(seenB).toEqual(expected);
      const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
      streams[0]!.listener({ kind: "renamed" });
      expect(warn).toHaveBeenCalledTimes(1);
      expect(seenA).toEqual(expected);
      warn.mockRestore();
      unsubscribeA();
      unsubscribeB();
    });
  });

  describe("extension snapshot metadata", () => {
    it("lists an installed extension's tags and exact pins, as an independent validator admits them", async () => {
      const { default: Ajv2020 } = await import("ajv/dist/2020");
      const { default: schema } = await import("../../🔌️plugin-source/🧬️schema/📦️extension-snapshot.json");
      const validate = new Ajv2020({ strict: true }).compile(schema);
      const metadata = { tags: ["tools", "viewers"], dependencies: [{ pluginId: "alpha", version: "=1.0.0" }] };
      const snapshot = { kind: "snapshot", epoch: "a".repeat(32), revision: 1, extensions: [{ extensionId: "ext-alpha", installedAt: 3, moduleUrl: "/installed/alpha.js", ...metadata }] };
      expect(validate(snapshot)).toBe(true);
      expect(validate({ ...snapshot, extensions: [{ ...snapshot.extensions[0], dependencies: [{ pluginId: "alpha", version: "^1.0.0" }] }] })).toBe(false);
      const { watch, streams } = recordingWatch();
      const source = createExtensionSource(extensionCatalog, watch);
      const unsubscribe = source.subscribe(() => {});
      streams[0]!.listener(snapshot);
      expect(await source.list()).toEqual([expect.objectContaining({ pluginId: "ext-alpha", ...metadata })]);
      unsubscribe();
    });
  });

  describe("createBundledPluginSource", () => {
    it("replays one snapshot for every registry entry without opening a stream", async () => {
      const bundledRegistry = [
        { pluginId: "alpha", moduleUrl: "/plugins/alpha.js" },
        { pluginId: "flow-extension-brep", moduleUrl: "/extensions/brep.js" },
      ] as const;
      const events: PluginSourceEvent[] = [];
      const source = createBundledPluginSource(bundledRegistry);
      const unsubscribe = source.subscribe((event) => events.push(event));
      expect(events).toEqual([]);
      await Promise.resolve();
      expect(events).toHaveLength(1);
      expect(events[0]?.kind).toBe("snapshot");
      if (events[0]?.kind !== "snapshot") throw new Error("expected snapshot");
      expect(events[0].plugins.map((row) => row.pluginId).sort()).toEqual(["alpha", "flow-extension-brep"]);
      unsubscribe();
    });
  });

}

const source: TestSource = { directory: dirname(dirname(dirname(fileURLToPath(import.meta.url)))), url: import.meta.url };
await registerTests1(vitest, { createTurnOutcomeBroadcast }, source);
await registerTests2(vitest, { AppRouter, dialectCoordinate }, source);
await registerTests3(vitest, { ActivationRegistry, DEFAULT_MAX_RESIDENT_ACTORS, OwnedResidentLedger, RUNTIME_METRICS_PUBLISH_INTERVAL_MS, ShardClient, intersectCapabilityGrants, residentActorCapFromMemory, runtimeMetricsDue }, source);
await registerTests4(vitest, { expandPluginRegistry }, source);
await registerTests5(vitest, { IoEntryGraph, dialectCoordinate, ioIdentify, ioRun }, source);
await registerTests6(vitest, { createBundledPluginSource, createDevPluginSource, createExtensionSource }, source);
