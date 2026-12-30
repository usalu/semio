import { PACKED_LOAD_SCOPE_PREFIX } from "../../../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/📥️loader/🟦️.ts";
import { createOpeningLossRegistry } from "./opening-loss.ts";
import { elementsSurfaceDeviceForViewport } from "../../../../../../../../🔨️modules/🖱️ui/📱️device/🟦️.ts";
import { createActorTrapRegistryV1 } from "./actor-trap.ts";
import { createDeadActorRouterV1 } from "./dead-actor.ts";
/** 🛰️ The process-wide actor-runtime singletons: shared shard client and activation registry, shard-loss recovery records, the boot shard-lost fault and the isolated-job drive store.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | PluginRuntime}, which re-exports every public name below so import specifiers stay unchanged.
 */

import { rendererOriginalWorkStock } from "@semio-tech/framework/canvas/renderer-work";
import { ActivationRegistry } from "@semio-tech/framework";
import { assertShardJspiAvailable } from "@semio-tech/framework/actor/shard-client/heartbeat";
import { ShardClient } from "@semio-tech/framework/actor/shard-client";
import { type ShardBudget } from "@semio-tech/framework/actor/shard-client/wire";
import { type ShardWorkerLike } from "@semio-tech/framework/actor/shard-client/quota";
import { shardWorkerUrl,DEFAULT_SHARD_BUDGET } from "@semio-tech/framework/actor/shard-runtime";
import { OwnedResidentLedger } from "@semio-tech/framework/value/resident";
import { rendererResidentLedger } from "@semio-tech/framework/canvas/renderer-resident";
import { browserSupportV1, showUnsupportedBrowserV1, UNSUPPORTED_BROWSER_TEXTS_V1, watchPackedLoadsV1, packedLoadScopeV1 } from "../../../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🪟️notice/🟦️.ts";
import { notePluginLoadProgressForInFlightV1 } from "../🫀️load-progress/🟦️.ts";

//#region 🔖️plugin-runtime
//#region 🔖️ActorAdapter
/**
 * 🧵️ H1-react — replaces the deleted `acquirePluginModule`/`PluginModuleLease` (one Worker per
 * plugin, `📓️terra-H2-web-shard-report.md`'s "must not exist" list) with the pooled `ShardClient` +
 * `ActivationRegistry` design-runtime.md §1/§3 specifies. ONE `ShardClient` (bounded worker pool,
 * `min(hardwareConcurrency-1,4)` shards) and ONE `ActivationRegistry` (manifest-only activation, LRU
 * suspend/resume) for the whole tab — every `loadPluginModule` call shares them, matching the design's
 * "ShardClient... replaces PluginWorkerClient" framing (one pool, not one per caller). Lazily
 * constructed on first use so a pure SSR/test import of this module never touches `Worker`/
 * `navigator`. */
/** 🛣️ 🩺️ The shard worker URL is now the ONE `SHARD_WORKER_URL` `🎭️actor/🧵️shard-runtime/🟦️.ts`
 * already publishes (and the wgpu bridge already uses), asserted equal to the schema-owned
 * distribution route authority (`🔌️plugin/📇️registry/📦️deployment/🛣️routes.json` +
 * `MODULE_SHARD_DIRECTORY` + `SHARD_WORKER_FILE`) by that module's own suite.
 *
 * This file used to declare its own worker path: an ASCII transliteration of the route (`_shard`
 * beneath an ASCII `plugin-modules`) that exists NOWHERE else in the repository. Vite answered it with the
 * SPA fallback (`200 text/html`, measured against the live served shell on 2026-09-05, versus
 * `200 text/javascript` for the canonical route), a module `Worker` refuses an HTML body, and that
 * failure reaches the page as a parent-side `error` event carrying no message at all. Every shard in
 * the pool therefore died at spawn, the boot logged four anonymous `shard N worker error Event` lines,
 * and the ~60 downstream `timeout loading <plugin>` faults all descended from that one dead path. */

/** ⛽️ Provisional constant turn budget — same honestly-flagged gap `🌉️ProgramBridge/🎯️targets/🧊️wgpu/🦀️.rs`'s
 * native `TURN_BUDGET` documents ("until the DRR scheduler threads a real per-lane one through");
 * this is that same budget's web twin, field-for-field against `ShardBudget`. */
export {DEFAULT_SHARD_BUDGET};

/** 💼️ Isolated `step-job` slices that share one serialized actor admission.
 * One slice per admission lets a 120ms `fillBuildTick` poll starve a fill plan
 * (browser-measured 2026-09-10: 5 slices / 30s, still in token-admit, Count=0).
 * Native `ShardLoop::pump` grants many job slices per turn; the browser driver
 * must batch the same way. */
export function isolatedJobStepsPerSerializedAdmission(stepsPerYield: number): number {
  return Math.max(1, stepsPerYield);
}

/** ⏱️ Wall budget of one serialized Isolated job admission: about two frames of guest steps (the guest bounds each step at 8 ms), so a command turn queued behind the job waits for at most this slice and one step, never for a whole batch of {@link isolatedJobStepsPerSerializedAdmission}. */
export const ISOLATED_JOB_ADMISSION_WALL_MS = 16;

/** 🤝️ Whether an Isolated job hands its lane back before its batch is spent: a command (a multi-turn Commit or Tick) is queued behind it, or its wall slice is gone. Without this every continuation turn of a queued command waited a whole 32-step batch (about 260 ms), so a 16-turn Commit waited about 4 s behind a re-solve. */
export function isolatedJobYieldsLane(queuedCommands: number, elapsedMs: number): boolean {
  return queuedCommands > 0 || elapsedMs >= ISOLATED_JOB_ADMISSION_WALL_MS;
}

/** 🛤️ An Isolated job's step batches queue on `Background`, below commands (`Interactive`) and UI drains (`UserVisible`): on `Interactive` every next batch out-ranked the drain that renders a just-committed edit, so a FEM inspection edit showed its value only when the background re-solve ended, about 11 s later (ticket 26/11/22, `fem-resolve-latency-2026-12-06.md`). */
export const ISOLATED_JOB_STEP_LANE = "Background";

/** 🗳️ True on every `stride` Isolated step so fillBuildTick can poll Count without grabbing every admission. */
export function isolatedJobUiPollEverySteps(step: number, stride = 128): boolean {
  return step > 0 && step % Math.max(1, stride) === 0;
}

let isolatedJobDriveDepth = 0;
let isolatedJobUiPollDue = 0;
const isolatedJobDriveListeners = new Set<() => void>();

function notifyIsolatedJobDrive(): void {
  for (const listener of isolatedJobDriveListeners) listener();
}

/** 🏗️ Marks an Isolated job pump as holding the actor so fillBuildTick can yield the serialize lock. */
export function beginIsolatedJobDrive(): void {
  isolatedJobDriveDepth += 1;
  notifyIsolatedJobDrive();
}

/** 🏗️ Ends one Isolated job pump; clears leftover UI-poll tokens when the last drive drops. */
export function endIsolatedJobDrive(): void {
  isolatedJobDriveDepth = Math.max(0, isolatedJobDriveDepth - 1);
  if (isolatedJobDriveDepth === 0) isolatedJobUiPollDue = 0;
  notifyIsolatedJobDrive();
}

/** 🏗️ Queues one fillBuildTick while a drive is active so the guest can poll Count without starving step-job. */
export function requestIsolatedJobUiPoll(): void {
  isolatedJobUiPollDue += 1;
  notifyIsolatedJobDrive();
}

/** 🏗️ Consumes one queued Isolated-job UI poll. */
export function takeIsolatedJobUiPoll(): boolean {
  if (isolatedJobUiPollDue <= 0) return false;
  isolatedJobUiPollDue -= 1;
  notifyIsolatedJobDrive();
  return true;
}

/** 🏗️ True while PluginRuntime is pumping an Isolated job. */
export function isolatedJobDriveIsActive(): boolean {
  return isolatedJobDriveDepth > 0;
}

/** 🏗️ Subscribe to Isolated-job drive / poll-token changes. */
export function subscribeIsolatedJobDrive(listener: () => void): () => void {
  isolatedJobDriveListeners.add(listener);
  return () => {
    isolatedJobDriveListeners.delete(listener);
  };
}

/** 🏗️ Snapshot of the Isolated-job drive store for `useSyncExternalStore`. */
export function isolatedJobDriveSnapshot(): { readonly driving: boolean; readonly pollDue: number } {
  return { driving: isolatedJobDriveDepth > 0, pollDue: isolatedJobUiPollDue };
}

/** 🧮️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (terra-web-plugin-runtime): `min(hardwareConcurrency-1,
 * 4)` — the SAME physical bound `getShardClient`'s own worker-pool `shardCount` uses (design-runtime.md
 * §1 `ShardTable`), factored out once so it never drifts between the two call sites that both mean
 * "how many wasm-boundary hops can genuinely run at once on this device": the shard pool itself, and
 * {@link loadPluginModulesInDependencyOrder}'s per-level boot concurrency (that function's own doc has
 * the "why reuse this exact number" reasoning). Falls back to `5` (so the clamp lands on `4`) when
 * `navigator.hardwareConcurrency` is unavailable (SSR/test), matching `getShardClient`'s own fallback. */
export function poolConcurrency(): number {
  const hardwareConcurrency = typeof navigator !== "undefined" && typeof navigator.hardwareConcurrency === "number" ? navigator.hardwareConcurrency : 5;
  return Math.max(1, Math.min(hardwareConcurrency - 1, 4));
}

/** 🚑️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (terra-web-plugin-runtime): `ShardClientOptions.onShardLost`'s
 * real production wiring — before this packet, the callback here only `console.error`'d (a shard's
 * whole actor roster silently stopped receiving turns, undetectable short of reading the console).
 * `ActivationRegistry.handleShardLost` (`🎠️kernel`, already coordinator-verified) is
 * the REAL restore path: it bumps each affected actor's generation, cancels its stale queue, and
 * `resume()`s it from its last checkpoint on a freshly rebuilt shard. Split out from
 * {@link buildShardClientOptions} (rather than inlined as an arrow there) purely so a test can call it
 * directly against a monkey-patched {@link sharedActivationRegistry} without constructing a real
 * `ShardClient`/`Worker`. */
const openingLossRegistry = createOpeningLossRegistry();
export const registerOpeningLoss = openingLossRegistry.register;

export const pluginActorTraps = createActorTrapRegistryV1({
  pluginOfActor: (actorId) => instanceRecoveryByActor.get(actorId)?.pluginId,
  client: () => getShardClient(),
  shardLost: (shardIndex, actorIds) => handlePluginShardLost(shardIndex, actorIds),
});

export function handlePluginShardLost(shardIndex: number, actorIds: readonly string[]): void {
  openingLossRegistry.lost(actorIds);
  const lost = releaseInstancesForLostActors(actorIds);
  getActivationRegistry().handleShardLost(shardIndex, actorIds);
  if (lost.length > 0) notifyPluginInstancesLost(shardIndex, lost);
}

const deadActors = createDeadActorRouterV1({
  release: (actorId) => {
    openingLossRegistry.lost([actorId]);
    return releaseInstancesForLostActors([actorId]);
  },
  recover: (actorId, message, lost) => {
    console.error(`PluginRuntime: guest of actor ${actorId} is dead: ${message}`);
    try {
      getActivationRegistry().cancel(actorId);
    } catch (error) {
      console.error(`PluginRuntime: freeing the dead actor ${actorId} failed`, error);
    }
    notifyPluginInstancesLost(null, lost);
  },
  creationCrashed: (actorId, message) => pluginActorTraps.trapped(actorId, message),
});

/** 🪦️ A guest that can take no further turn loses its instances exactly like a lost shard does, and its actor is cancelled so the shard frees it. */
export function handlePluginActorDead(actorId: string, message: string): void {
  deadActors.dead(actorId, message);
}

/** 🤫️ Tells the router that a plugin's lost instances are being recovered. */
export function setPluginRecoveringV1(pluginId: string, recovering: boolean): void {
  deadActors.setRecovering(pluginId, recovering);
}

/** 🚑️ One app instance that died with its shard — the plugin that owned it, the instance id the
 * shell knows it by, and the actor that hosted it. */
export type LostPluginInstance = {
  readonly pluginId: string;
  readonly instanceId: number;
  readonly actorId: string;
};

/** 🩺️ The typed fault a surface publishes when an app instance was lost with its worker and could
 * not be rebuilt. Distinct from `plugin.boot.shard-lost` on purpose: that one means the FIRST boot
 * was killed, this one means a live session was. */
export const PLUGIN_ACTOR_INSTANCE_LOST_FAULT = "plugin.actor-instance-lost";

/** 🚑️ Every live instance's recovery record, keyed by the actor that hosts it. Module-level (not a
 * per-handle closure) because `onShardLost` is a transport-level callback that knows only actor
 * ids — it has no handle to ask. Written by `createApp`, cleared by `destroyApp`/`dispose`. */
const instanceRecoveryByActor = new Map<string, LostPluginInstance & { readonly release: () => void }>();

const pluginInstanceLostSubscribers = new Set<(shardIndex: number | null, lost: readonly LostPluginInstance[]) => void>();

/** 🚑️ Subscribes to "an app instance died with its worker". Returns the unsubscribe. The shell is
 * the only correct listener: it is what called `createApp`, so it is the only party that can call it
 * again. */
export function onPluginInstancesLost(listener: (shardIndex: number | null, lost: readonly LostPluginInstance[]) => void): () => void {
  pluginInstanceLostSubscribers.add(listener);
  return () => { pluginInstanceLostSubscribers.delete(listener); };
}

function notifyPluginInstancesLost(shardIndex: number | null, lost: readonly LostPluginInstance[]): void {
  console.error(`PluginRuntime: ${PLUGIN_ACTOR_INSTANCE_LOST_FAULT} — ${lost.map((entry) => `${entry.pluginId}#${entry.instanceId}`).join(", ")} died with ${shardIndex === null ? "their guest" : `shard ${shardIndex}`} and must be re-created`);
  for (const listener of Array.from(pluginInstanceLostSubscribers)) {
    try {
      listener(shardIndex, lost);
    } catch (error) {
      console.error("PluginRuntime: an instance-lost listener threw", error);
    }
  }
}

/** 🧹️ Retires the runtime bookkeeping of every instance hosted by a lost actor and reports them.
 * Idempotent: an actor with no live instance (an extension's request actor, an instance already
 * destroyed) contributes nothing. */
function releaseInstancesForLostActors(actorIds: readonly string[]): readonly LostPluginInstance[] {
  const lost: LostPluginInstance[] = [];
  for (const actorId of actorIds) {
    const record = instanceRecoveryByActor.get(actorId);
    if (!record) continue;
    instanceRecoveryByActor.delete(actorId);
    lost.push({ pluginId: record.pluginId, instanceId: record.instanceId, actorId });
    try {
      record.release();
    } catch (error) {
      console.error(`PluginRuntime: releasing lost instance ${record.pluginId}#${record.instanceId} threw`, error);
    }
  }
  return lost;
}

/** 🚑️ Test seam + the one writer: binds an actor to the instance it hosts so a shard loss can
 * retire and announce it. */
export function rememberInstanceForRecovery(record: LostPluginInstance & { readonly release: () => void }): void {
  instanceRecoveryByActor.set(record.actorId, record);
}

/** 🧹️ Forgets a recovery record for an instance that closed normally. */
export function forgetInstanceForRecovery(actorId: string): void {
  instanceRecoveryByActor.delete(actorId);
}

/** 🎭️ Split out from {@link getShardClient} so a test can construct a REAL `ShardClient` (exercising
 * its actual lane/heartbeat/dispose machinery) against a FAKE `createWorker` — `getShardClient` itself
 * is untestable in isolation since it hardcodes a real DOM `Worker`, which this suite's `jsdom`
 * environment doesn't provide. `createWorker` defaults to the real `Worker` constructor for every
 * production call (`getShardClient` never passes an override). */
export function buildShardClientOptions(createWorker: () => ShardWorkerLike = () => new Worker(shardWorkerUrl(), { type: "module", name: PACKED_LOAD_SCOPE_PREFIX + packedLoadScopeV1(document) }) as unknown as ShardWorkerLike): {
  readonly residentLedger: OwnedResidentLedger;
  readonly originalWorkStock: ReturnType<typeof rendererOriginalWorkStock>;
  readonly shardCount: number;
  readonly createWorker: () => ShardWorkerLike;
  readonly heartbeatTimeoutMs: number;
  readonly onActorTrap: (actorId: string, message: string) => void;
  readonly onActorDead: (actorId: string, message: string) => void;
  readonly onShardLost: (shardIndex: number, actorIds: readonly string[]) => void;
  readonly onLiveness: (shardIndex: number, phase: string | null) => void;
} {
  return {
    residentLedger: rendererResidentLedger(),
    originalWorkStock: rendererOriginalWorkStock(),
    shardCount: poolConcurrency(),
    createWorker,
    heartbeatTimeoutMs: 120_000,
    onActorTrap: (actorId, message) => console.error(`PluginRuntime: worker fault of actor ${actorId}: ${message}`),
    onActorDead: handlePluginActorDead,
    onShardLost: handlePluginShardLost,
    onLiveness: () => void notePluginLoadProgressForInFlightV1(),
  };
}

/** 🩺️ Typed boot fault for the ONE failure the shell retries rather than surfaces: the shard hosting
 * the primary plugin's first turn was taken down (watchdog kill under load, or a worker crash) and
 * `ShardClient.rebuild` already replaced it. Carries `code` so `windowFaultFromError` names the cause
 * on the error surface instead of leaking `shard 0 terminated` as the whole story. */
export const PLUGIN_BOOT_SHARD_LOST_FAULT = "plugin.boot.shard-lost";

export class PluginBootShardLostError extends Error {
  readonly code = PLUGIN_BOOT_SHARD_LOST_FAULT;
  constructor(pluginId: string, cause: unknown) {
    super(`${PLUGIN_BOOT_SHARD_LOST_FAULT}: primary program ${pluginId} lost its shard twice while booting (${cause instanceof Error ? cause.message : String(cause)})`);
  }
}

let sharedShardClient: ShardClient | null = null;
export function getShardClient(): ShardClient {
  if (sharedShardClient) return sharedShardClient;
  if (typeof document !== "undefined" && !showUnsupportedBrowserV1(window, UNSUPPORTED_BROWSER_TEXTS_V1, browserSupportV1(window))) watchPackedLoadsV1(document);
  assertShardJspiAvailable();
  sharedShardClient = new ShardClient(buildShardClientOptions());
  sharedShardClient.startWatchdog();
  return sharedShardClient;
}

/** 📈️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (terra-web-plugin-runtime) — metrics-publisher ownership
 * decision: `autoStartMetricsPublisher` is left at its default (`false`) here, DELIBERATELY. This
 * function is the constructor call site, yes, but it is not the DELIBERATE-choice construction site
 * `ActivationRegistryOptions.autoStartMetricsPublisher`'s own doc asks for — `getActivationRegistry` is
 * a lazy, shared, module-wide singleton created on the FIRST `loadPluginModule` call from anywhere (a
 * plugin boot, not a user action), with no relationship to whether anyone is actually watching
 * `metricsBus` right now. Turning it on here would start a real 2 Hz `setInterval` the moment the
 * first plugin loads, for the lifetime of the tab, regardless of whether the task-manager window
 * (`🧵️TaskManager/🟦️.tsx`'s own header doc: still registrar-only, unmounted work) — the
 * registry's own ONLY real subscriber — is even open. The deliberate choice belongs to whichever
 * construction site mounts that consumer (`🏛️ShellHost`, registrar-only per this packet's lease) —
 * turning this on here would silently change a shared default for every other current/future
 * consumer of this singleton, exactly what `autoStartMetricsPublisher` exists to prevent. */
let sharedActivationRegistry: ActivationRegistry | null = null;
export function getActivationRegistry(): ActivationRegistry {
  sharedActivationRegistry ??= new ActivationRegistry({ shardClient: getShardClient(), defaultBudget: DEFAULT_SHARD_BUDGET, memoryDevice: () => elementsSurfaceDeviceForViewport({ width: globalThis.screen?.width ?? Number.NaN, height: globalThis.screen?.height ?? Number.NaN }) });
  return sharedActivationRegistry;
}

/** 🧵️ The actor runtime this tab's plugins run on, for `🧵️TaskManager` — `null` until the first plugin load
 * has created it. Never creates one itself: a task manager watching an empty runtime must not start the
 * shard worker pool just by being opened. */
export function pluginRuntimeActivationRegistryV1(): ActivationRegistry | null {
  return sharedActivationRegistry;
}

/** 🧩️ Indexes a loaded extension program under its loaded parent program, so activating the parent activates the
 * extension — for programs outside the build-time catalog (a hub document's catalog-resolved programs). */
export function registerProgramExtensionV1(parentPluginId: string, extensionPluginId: string): void {
  getActivationRegistry().registerExtension(parentPluginId, extensionPluginId);
}
//#endregion 🔖️ActorAdapter
//#endregion 🔖️plugin-runtime

//#region 🔖️DependencyOrderedBoot
/** 🧪️ The live state cells of the shared shard client and activation registry, as a getter/setter pair a test swaps. */
export function pluginRuntimeShardTestStateV1() {
  return {
    get sharedActivationRegistry() { return sharedActivationRegistry; },
    set sharedActivationRegistry(value: typeof sharedActivationRegistry) { sharedActivationRegistry = value; },
    get sharedShardClient() { return sharedShardClient; },
    set sharedShardClient(value: typeof sharedShardClient) { sharedShardClient = value; },
  };
}
//#endregion 🔖️DependencyOrderedBoot
