/** 🚚️ Phases 6 and 7 of `loadPluginModule`: the spawned-job driver with host-effect routing, and the turn pump with the typed-operation continuation drain.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | PluginRuntime}, which re-exports every public name below so import specifiers stay unchanged.
 */

import { decodeAppFrame, encodeAppFrame, faultDisplayMessage } from "@semio-tech/framework/app-channel";
import { decodePackValue } from "@semio-tech/framework/packs";
import { FRAMEWORK_RESERVED_JOB_KIND, SemioFaultError } from "@semio-tech/framework";
import { type PluginDispatchHintV1 } from "@semio-tech/framework";
import { createShardCommandIngressPages, type ShardEventEnvelope, type ShardJobStep } from "@semio-tech/framework/actor/shard-client/wire";
import { hostContinuations } from "@semio-tech/framework/async/continuation";
import { drainTypedOperationBatches, typedOperationResult, TYPED_OPERATION_LANE_HOST_CANCEL, wireHostEffect, wireTurnStatusTag } from "@semio-tech/framework/actor/wire-turn";
import {decodeHostCancel,decodeHostReceipt,hostEffectKey,hostReceiptMatchesV1,HostEffectLedger,type HostEffectToken} from "../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📨️host-receipt/🟦️.ts";
import { type ActorDocumentMessagePortV1 } from "@semio-tech/framework/backbone/binding";
import { beginSpawnedJobV1 } from "../💼️job-ledger/🟦️.ts";
import { isGuestBlobEffect } from "../🛰️runtime-singletons/guest-blob-effect.ts";
import { isLinkedReadEffect } from "../🛰️runtime-singletons/linked-read-effect.ts";
import {
  coerceWireBytes,
  commandIngressFaultDisplay,
  documentPortHotBytes,
  shellFrameBytes,
  type WireTurnResult,
  type WireVariant
} from "../🪝️wire-codec/🟦️.ts";
import { createOriginalMediaExchange, withOriginalMediaDocumentTurnV1 } from "./original-media-exchange.ts";
import { originalMediaRequest } from "./original-media-wire.ts";
import { commandIngressFaultError, consumeTypedOperationEffects, noteStartedOperationV1, publishOperationFault, registerHostCancellation as registerCancellationOwner, settleOperationFault, typedOperationAcknowledgements, typedOperationFaultError, withTypedOperationCall, type TypedOperationCall } from "../📬️typed-result/🟦️.ts";
import {
  beginIsolatedJobDrive,
  DEFAULT_SHARD_BUDGET,
  endIsolatedJobDrive,
  ISOLATED_JOB_STEP_LANE,
  isolatedJobStepsPerSerializedAdmission,
  isolatedJobUiPollEverySteps,
  isolatedJobYieldsLane,
  requestIsolatedJobUiPoll
} from "../🛰️runtime-singletons/🟦️.ts";
import { commandIngressBusyV1, subscribeCommandIngressReleaseV1, commandIngressQueuedV1, commandStallWatch, drainIngressBoundaryRunsV1, runBesideCommandIngressV1, serializeCommandIngressForActor, waitForCommandIngressContinuationV1, wakeCommandIngressContinuationV1, watchPluginTurnIngressV1 } from "../🧵️turn-dispatch/🟦️.ts";
import { commandNoProgressMessageV1, createNoProgressWatchV1, drainPollLaneV1, commandStalledMessageV1, type CommandStallProgressV1, isCommandStalledFaultV1 } from "../⏱️command-stall/🟦️.ts";
import { compactAcknowledgedTurns } from "../🔁️turn-settle/📥️acknowledged/🟦️.ts";
import type { NaturalSourceLaneV1 } from "../📚️natural-source/🚪️runtime/🟦️.ts";
import { commandIngressContinuationCeilingV1, commandIngressDrainContinuesV1, COMMAND_INGRESS_IDLE_WALL_MS, commandIngressNeedsReplyStampV1, commandIngressUnownedV1, PLUGIN_UI_CONTINUATION_LIMIT, settleAcknowledgedPluginTurns, settlePluginTurn } from "../🔁️turn-settle/🟦️.ts";
import { yieldPluginUiContinuation } from "../⏩️continuation-yield/🟦️.ts";
import { calmByPollingV1, createCommitOrderV1, followUpUnitsV1 } from "../🤫️commit-order/🟦️.ts";
import {
  partitionChannelHostEffectsV1,
  pendingCompletionEffects,
  pendingTurnEffects,
  PLUGIN_OPERATION_DRAIN_BUDGET,
  PLUGIN_OPERATION_EFFECT_CAPACITY
} from "../🏁️operation-completion/🟦️.ts";
import { encodedFrameReplySequence, inspectEncodedAppCommand, noteGuestIngressV1, promoteShellSendMessages } from "../📥️invocation-frames/🟦️.ts";
import { createStartedOperationObserverV1 } from "../📥️invocation-frames/started-operation.ts";
import { createInstanceTable, type PluginHandleScope } from "../🪢️handle-scope/🟦️.ts";
import { wireEffectToFriendly } from "../🪟️retained-ui-patch/🟦️.ts";
import { createRetainedUiIntake } from "../🧺️handle-ui-intake/🟦️.ts";

type EffectDocumentPort = Pick<ActorDocumentMessagePortV1, "uri" | "send" | "sendRefusal">;

//#region 🔖️plugin-runtime
/** 🎞️ The spawned-job progress lane of Phase 6: listeners per instance and the per-job coalescing clock. */
function createSpawnedJobProgressLane() {
  /** 🎞️ Coalesces a running job's progress into the shell's operation-progress refresh lane: at most one
   * full refresh per {@link PLUGIN_JOB_PROGRESS_REFRESH_MS} per job, so a job publishing on every slice
   * repaints at a bounded cadence while a job that reports nothing costs no repaint at all. */
  const PLUGIN_JOB_PROGRESS_REFRESH_MS = 120;
  /** 🪙️ How many times its own cost a progress refresh leaves to the job before the next one, so showing progress takes at most a fifth of the drive. */
  const PLUGIN_JOB_PROGRESS_SHARE = 4;
  const nextJobProgressRefreshMs = new Map<string, number>();
  const spawnedJobProgressListeners = new Map<number, Set<() => void>>();
  const subscribeSpawnedJobProgress = (instanceId: number, listener: () => void): (() => void) => {
    const listeners = spawnedJobProgressListeners.get(instanceId) ?? new Set<() => void>();
    listeners.add(listener);
    spawnedJobProgressListeners.set(instanceId, listeners);
    return () => {
      listeners.delete(listener);
      if (listeners.size === 0) spawnedJobProgressListeners.delete(instanceId);
    };
  };
  const notifySpawnedJobProgress = (instanceId: number): void => {
    for (const listener of [...(spawnedJobProgressListeners.get(instanceId) ?? [])]) {
      try { listener(); }
      catch (error) {  }
    }
  };
  const publishSpawnedJobProgress = (instanceId: number, key: string): boolean => {
    const now = performance.now();
    if (now < (nextJobProgressRefreshMs.get(key) ?? -Infinity)) return false;
    nextJobProgressRefreshMs.set(key, now + PLUGIN_JOB_PROGRESS_REFRESH_MS);
    notifySpawnedJobProgress(instanceId);
    return true;
  };
  /** ⏳️ The lane time a batch waited is what the refreshes before it cost the job; the next one is held back by a multiple of it. */
  const settleSpawnedJobLaneWait = (key: string, waitedMs: number): void => {
    nextJobProgressRefreshMs.set(key, Math.max(nextJobProgressRefreshMs.get(key) ?? -Infinity, performance.now() + PLUGIN_JOB_PROGRESS_SHARE * waitedMs));
  };
  /** 🏁️ A job's terminal is its last progress: once its completion turn has installed the surfaces it dirtied, the shell repaints them
   * unthrottled. That turn routes no shell frame, so without this the final frame waited for an unrelated later refresh. */
  const publishSpawnedJobTerminal = (instanceId: number, key: string): void => {
    nextJobProgressRefreshMs.delete(key);
    notifySpawnedJobProgress(instanceId);
  };
  return { nextJobProgressRefreshMs, subscribeSpawnedJobProgress, publishSpawnedJobProgress, settleSpawnedJobLaneWait, publishSpawnedJobTerminal };
}

/** 🛑️ Consecutive `backpressure` answers while idle (no deferred events, no command owner, nothing to advance) after which a command page is refused for good: offering it again cannot change the answer, and spinning holds the actor's whole command lane, which also starves its job slices. Measured 2026-11-24: healthy refusals repeat a few times at most. */
export const PAGE_IDLE_REFUSAL_LIMIT = 256;

/** 💼️ Phase 6 of {@link loadPluginModule}: the host half of `Effect::SpawnJob` (isolated and reserved-tool job drives),
 * the shell-facing spawned-job progress lane and the one choke point every turn's host effects pass through.
 * `turns` is the late-bound door back into the turn pump: a job completion re-arms the typed-operation drain, and
 * the pump in turn routes its effects through this driver. */
export function createSpawnedJobDriver(scope: PluginHandleScope, instances: ReturnType<typeof createInstanceTable>, ui: ReturnType<typeof createRetainedUiIntake>, turns: { readonly drainTypedOperations: (instanceId: number) => Promise<void> }) {
  const { pluginId, shardClient, state, closingInstances, actorIdByInstance, documentBindings, turnOutcomes } = scope;
  const { requireActorId, submitTurn } = instances;
  const { acceptUiPatches } = ui;
  const { nextJobProgressRefreshMs, subscribeSpawnedJobProgress, publishSpawnedJobProgress, settleSpawnedJobLaneWait, publishSpawnedJobTerminal } = createSpawnedJobProgressLane();
  type HostOwner = {actorId:string;activation:ReturnType<typeof shardClient.captureActorActivation>;ledger:HostEffectLedger;signals:Map<string,AbortController>};
  const hostOwners=new Map<number,HostOwner>();
  const hostCancellations=new Map<number,{actorId:string;unregister:()=>void}>();
  const hostOwner=(instanceId:number):HostOwner=>{
    let owner=hostOwners.get(instanceId);
    if(!owner){const actorId=requireActorId(instanceId);owner={actorId,activation:shardClient.captureActorActivation(actorId),ledger:new HostEffectLedger(),signals:new Map()};hostOwners.set(instanceId,owner);}
    if(requireActorId(instanceId)!==owner.actorId)throw Error("host-effect.retired");owner.activation.assertActive();return owner;
  };
  const signalFor=(owner:HostOwner,token:HostEffectToken):AbortController=>{const key=hostEffectKey(token);let signal=owner.signals.get(key);if(!signal){if(owner.signals.size>=4096)throw Error("host-effect.capacity");signal=new AbortController();owner.signals.set(key,signal);}return signal;};
  const retireHostDocumentEffects=(instanceId:number):void=>{const registration=hostCancellations.get(instanceId);hostCancellations.delete(instanceId);registration?.unregister();const owner=hostOwners.get(instanceId);if(!owner)return;hostOwners.delete(instanceId);for(const signal of owner.signals.values())signal.abort();owner.signals.clear();owner.ledger.retire();};
  const registerHostCancellation=(instanceId:number,actorId:string):(()=>void)=>{if(requireActorId(instanceId)!==actorId)throw Error("host-effect.foreign-actor");hostCancellations.get(instanceId)?.unregister();const registration={actorId,unregister:()=>{}};registration.unregister=registerCancellationOwner(instanceId,bytes=>{const token=decodeHostCancel(bytes);if(!token||token.receiver!==instanceId||hostCancellations.get(instanceId)!==registration)return false;try{const owner=hostOwner(instanceId);if(owner.actorId!==actorId)return false;signalFor(owner,token).abort();return true;}catch{return false;}});hostCancellations.set(instanceId,registration);return()=>{if(hostCancellations.get(instanceId)===registration)retireHostDocumentEffects(instanceId);else registration.unregister();};};
  const adoptHostDocumentEffect=(instanceId:number,operation:bigint,generation:bigint,sequence:number,attempt:number):void=>{const owner=hostOwner(instanceId);owner.ledger.adopt(hostEffectKey({receiver:instanceId,operation,generation,sequence,attempt}));};
  const hostDocumentCancellationSignal=(instanceId:number,operation:bigint,generation:bigint,sequence:number,attempt:number):AbortSignal=>signalFor(hostOwner(instanceId),{receiver:instanceId,operation,generation,sequence,attempt}).signal;
  /** 💼️ In-flight `spawn-job` drives, keyed by actor activation and job. A guest re-emitting the same `job` id
   * (a replayed turn, a checkpoint restore) must never open a second `start-job` for one owner. */
  type JobActivation = ReturnType<typeof shardClient.captureActorActivation>;
  const jobKey = (activation:JobActivation,job:bigint):string => `${activation.actorId}#${activation.activationGeneration}#${job}`;
  const drivingJobs = new Set<string>();
  const finishedReservedJobs = new Set<string>();
  /** 🏃️ The jobs the guest still owns: admitted by `start-job` and not yet terminal, in the actor's own ingress order. */
  const runningJobs = new Set<string>();
  const publishOpeningTurn = (instanceId: number, settled: WireTurnResult, activation:JobActivation): void => {
    const frames: Uint8Array[] = [], leftover: WireVariant[] = [];
    for (const effect of routeHostEffects(instanceId, settled.effects, undefined, "opening", activation)) { const frame = shellFrameBytes(effect, instanceId); if (frame) frames.push(frame); else leftover.push(effect); }
    if (leftover.length) { const pending = [...(pendingTurnEffects.get(instanceId) ?? []), ...leftover]; if (pending.length > PLUGIN_OPERATION_EFFECT_CAPACITY) throw new Error("actor-timer.opening-effect-capacity"); pendingTurnEffects.set(instanceId, pending); }
    if (frames.length) turnOutcomes.push({ instanceId, frames });
  };
  /** 📬️ Returns a background turn's effects to its completion, invocation or standing subscriber; a `reserved` job whose completion turn answers a fault instead of `OperationCompleted` settles that job's operation with the fault (its operation id IS its job id), so its waiter never hangs until the settle watchdog. */
  const publishBackgroundTurn = (instanceId: number, effects: readonly WireVariant[], port: EffectDocumentPort | undefined, route: "timer" | "job-completion" | "document-query", invocation: boolean, activation:JobActivation, reserved?: bigint): void => {
    const frames: Uint8Array[] = [], leftover: WireVariant[] = [];
    for (const effect of routeHostEffects(instanceId, effects, port, route, activation)) {
      const frame = shellFrameBytes(effect, instanceId);
      if (frame) frames.push(frame);
      else leftover.push(effect);
    }
    const decoded = frames.map(frame => decodeAppFrame(frame));
    const completed = decoded.some(frame => "OperationCompleted" in frame);
    const refusal = reserved !== undefined && !completed ? decoded.find((frame): frame is Extract<typeof frame, { readonly Error: unknown }> => "Error" in frame && frame.Error.in_reply_to === null) : undefined;
    if (reserved !== undefined && refusal !== undefined) {
      const text = faultDisplayMessage(refusal.Error.fault, decodePackValue), code = text.split(": ", 1)[0]!;
      settleOperationFault(instanceId, reserved, typedOperationFaultError(JSON.stringify({ code, message: text.slice(code.length + 2) })));
    }
    const { reply, unsolicited } = partitionChannelHostEffectsV1(leftover, completed || invocation, false);
    const pending = completed ? pendingCompletionEffects : pendingTurnEffects;
    if (reply.length > 0) {
      const combined = [...(pending.get(instanceId) ?? []), ...reply];
      if (combined.length > PLUGIN_OPERATION_EFFECT_CAPACITY) throw new Error("actor-" + route + ".effect-capacity");
      pending.set(instanceId, combined);
    }
    if (frames.length > 0) turnOutcomes.push({ instanceId, frames });
    scope.unsolicitedHostEffects.publish(instanceId, unsolicited.map(wireEffectToFriendly).filter(effect => effect !== null));
  };
  const deliverTimer = async (instanceId: number, actorId: string, activation: ReturnType<typeof shardClient.captureActorActivation>, id: bigint): Promise<void> => {
    await serializeCommandIngressForActor(actorId, async () => {
      if (state.disposing || closingInstances.has(instanceId) || actorIdByInstance.get(instanceId) !== actorId) throw new Error("actor-timer.retired");
      activation.assertActive();
      const port = documentBindings.get(instanceId)?.port.acquireTurn();
      try {
        const settled = await withTypedOperationCall(actorId, `timer#${instanceId}`, async call => settlePluginTurn(actorId, await submitTurn(actorId, [{ kind: "timer", payload: { id } }], { activation }), "Interactive", new Set(), turn => acceptUiPatches(instanceId, turn), true, activation, call));
        publishBackgroundTurn(instanceId, settled.effects, port ?? undefined, "timer", false, activation);
        if (wireTurnStatusTag(settled.status) === "more-work") void turns.drainTypedOperations(instanceId);
      } finally { port?.release(); }
    });
    await flushReservedJobDrives();
  };
  /** 🛑️ Cancels a job only while the guest owns it, as `ShardLoop::pump` does with its `running_jobs`: a terminal reached ahead
   * of the cancel in the actor's ingress order already released the job, and the guest refuses a cancel without an owner. */
  const cancelOwnedJob = (activation:JobActivation, job: bigint): Promise<boolean> => serializeCommandIngressForActor(activation.actorId, async () => {
    const key = jobKey(activation,job);
    if (!runningJobs.has(key)) return false;
    await shardClient.cancelJob(activation, job);
    runningJobs.delete(key);
    return true;
  });
  const cancelSpawnedJob = (instanceId: number, activation:JobActivation, job: bigint): void => {
    void cancelOwnedJob(activation, job).catch(error => turnOutcomes.push({ instanceId, error }));
  };
  /** 🧹️ A drive that ends before its job's terminal (its instance closed, or a step failed) cancels the job it still owns:
   * an orphaned guest job is never stepped, closed or released again, so the actor never quiesces and its stock is never renewed
   * (`🎭️actor/🎟️retained-turn` `OriginalStockSuccession`). */
  const releaseSpawnedJob = (instanceId: number, activation:JobActivation, job: bigint): void => {
    if (state.disposing) { runningJobs.delete(jobKey(activation,job)); return; }
    try { activation.assertActive(); } catch { runningJobs.delete(jobKey(activation,job)); return; }
    cancelSpawnedJob(instanceId, activation, job);
  };
  const pendingReservedJobDrives: Promise<void>[] = [];
  const flushReservedJobDrives = async (): Promise<void> => {
    const batch = pendingReservedJobDrives.splice(0);
    if (batch.length === 0) return;
    await Promise.all(batch);
  };

  /** ⛽️ The budget one `step-job` is granted. `fuel` is a WIT `u64`, hence a `bigint` — the same
   * reshaping `ShardLoop::pump` does natively (`🖥️host/🧵️shard/🦀️.rs:146-147`,
   * `job_budget_from_grant`), so a job slice on this target costs what it costs on the native one. */
  const jobStepBudget = { fuel: BigInt(DEFAULT_SHARD_BUDGET.fuel), deadlineMs: DEFAULT_SHARD_BUDGET.wallMs } as const;

  /** 📏️ Steps driven back to back before yielding the main thread, so a long plan never blocks a
   * frame. `yieldPluginUiContinuation` is deliberately not a `setTimeout` chain (its own doc: a
   * hidden tab throttles those to one tick a second). */
  const PLUGIN_JOB_STEPS_PER_YIELD = 32;

  /** 🏁️ Feeds one job's terminal back into the guest as `events::job-completed` — the event
   * `⚛️reactor/🔄️turn/🦀️.rs:327-344` resolves the guest's own parked `spawn_job` request with
   * (`RequestId(job)` IS the job id). Without this the guest waits forever on a job the host already
   * finished. `job-progress` is deliberately NOT delivered per slice: the guest ignores its payload
   * (`⚛️reactor/🔄️turn/🦀️.rs:317` only marks the surface dirty) and one whole actor turn per slice
   * would cost more than the repaint is worth. */
  const deliverJobCompletionTurn = async (instanceId: number, actorId: string, activation:JobActivation, job: bigint, outcome: ShardJobStep, port: EffectDocumentPort | undefined, invocation: boolean, reserved = false): Promise<void> => {
    if (outcome.status === "running") throw new Error("plugin.job-completion-not-terminal");
    const val = Array.from(outcome.value);
    const payload = { job, outcome: outcome.status === "done" ? { tag: "ok", val } : { tag: "fault", val } };
    const settled = await withTypedOperationCall(actorId, `job-completion#${instanceId}`, async (call) => {
      activation.assertActive();
      noteGuestIngressV1(instanceId);
      return settlePluginTurn(actorId, await submitTurn(actorId, [{ kind: "job-completed", payload }], { lane: "Background", activation }), "Background", new Set(), (turn) => acceptUiPatches(instanceId, turn), true, activation, call);
    });
    publishBackgroundTurn(instanceId, settled.effects, port, "job-completion", invocation, activation, reserved ? job : undefined);
    if (wireTurnStatusTag(settled.status) === "more-work") hostContinuations.schedule(() => void turns.drainTypedOperations(instanceId), 0, `operation-wake#${instanceId}`);
  };
  const deliverJobCompletion = async (instanceId: number, actorId: string, activation:JobActivation, job: bigint, outcome: ShardJobStep): Promise<void> => {
    await serializeCommandIngressForActor(actorId, async () => {
      const turn = documentBindings.get(instanceId)?.port.acquireTurn();
      try { await deliverJobCompletionTurn(instanceId, actorId, activation, job, outcome, turn ?? undefined, false); }
      finally { turn?.release(); }
    });
    await flushReservedJobDrives();
  };

  /** 💼️ The host half of `Effect::SpawnJob` on this target: `start-job` once, then one `step-job`
   * per turn of this loop until the guest answers `done`/`failed`, then one `job-completed` event
   * back into the actor. This is the browser counterpart of `ShardLoop::pump`'s `running_jobs` walk
   * (`🔌️plugin/🖥️host/🧵️shard/🦀️.rs:359`, :1714-1765). Before ticket 26/09/02 W-J nothing on this
   * target started or stepped an isolated job at all — the effect was dropped unmapped in
   * `wireEffectToFriendly`, so every plugin-authored job silently never ran.
   *
   * ⛽️ A job is bounded PER SLICE and never over its lifetime, exactly as `ShardLoop::pump` bounds it:
   * every `step-job` carries {@link jobStepBudget} (`job_budget_from_grant`'s web twin) and the loop
   * ends only when the guest's own `BoundedJob::step` answers `done`/`failed`, or when the instance
   * this drive belongs to goes away. Ticket 26/09/02/PUZZLE-3D-END-TO-END W-J shipped a fixed
   * 65 536-step LIFETIME cap here instead: a real `semio.puzzle3d.fill` plan (up to
   * `PUZZLE3D_FILL_COUNT_MAX = 1000` placements over a whole document census) reaches that in ~40 s of
   * ticking, and the cancel it then issued tore the guest's live envelope down mid-run — browser-
   * measured 2026-09-10 as `unreachable` → `shard 0 lost` → `actor-activation.revoked` on every later
   * call. A host may not decide a plan is over; only its owner may. */

  const driveSpawnedJob = async (instanceId: number, actorId: string, activation:JobActivation, job: bigint, kind: string, input: Uint8Array): Promise<void> => {
    const key = jobKey(activation,job);
    if (drivingJobs.has(key)) return;
    drivingJobs.add(key);
    const live = (): boolean => { if(state.disposing || closingInstances.has(instanceId) || actorIdByInstance.get(instanceId) !== actorId)return false; try{activation.assertActive();return true;}catch{return false;} };
    const ledgerEntry = beginSpawnedJobV1({
      key,
      pluginId,
      actorId,
      instanceId,
      job,
      kind,
      startedAtMs: Date.now(),
      cancel: () => cancelSpawnedJob(instanceId, activation, job),
    });
    try {
      beginIsolatedJobDrive();
      await serializeCommandIngressForActor(actorId, async () => {
        await shardClient.startJob(activation, job, kind, input);
        runningJobs.add(key);
      });
      let step = 0;
      while (live()) {
        const batch = isolatedJobStepsPerSerializedAdmission(PLUGIN_JOB_STEPS_PER_YIELD);
        const progressed = { value: false };
        const requestedMs = performance.now();
        const outcome = await serializeCommandIngressForActor(actorId, async () => {
          const admittedMs = performance.now();
          settleSpawnedJobLaneWait(key, admittedMs - requestedMs);
          let last: ShardJobStep | undefined;
          for (let i = 0; i < batch; i += 1) {
            last = await shardClient.stepJob(activation, job, jobStepBudget);
            step += 1;
            if (last.status === "running" && last.progress && last.progress.byteLength > 0) progressed.value = true;
            if (last.status !== "running") {
              runningJobs.delete(key);
              return last;
            }
            if (isolatedJobYieldsLane(commandIngressQueuedV1(actorId), performance.now() - admittedMs)) break;
          }
          return last ?? { status: "failed" as const, value: new TextEncoder().encode("plugin.job-step-empty") };
        }, ISOLATED_JOB_STEP_LANE);
        if (outcome.status !== "running") {
          if (live()) {
            await deliverJobCompletion(instanceId, actorId, activation, job, outcome);
            if (live()) publishSpawnedJobTerminal(instanceId, key);
          }
          return;
        }
        ledgerEntry.step(step, progressed.value);
        const published = progressed.value && live() && publishSpawnedJobProgress(instanceId, key);
        if (published || isolatedJobUiPollEverySteps(step)) requestIsolatedJobUiPoll();
        await yieldPluginUiContinuation();
      }
    } catch (error) {
      turnOutcomes.push({ instanceId, error });
      try {
        if (live() && await cancelOwnedJob(activation, job) && live()) await deliverJobCompletion(instanceId, actorId, activation, job, { status: "failed", value: new TextEncoder().encode("plugin.job-drive-failed") });
      } catch (failure) {
        turnOutcomes.push({ instanceId, error: failure });
      }
    } finally {
      ledgerEntry.end();
      endIsolatedJobDrive();
      releaseSpawnedJob(instanceId, activation, job);
      drivingJobs.delete(key);
      nextJobProgressRefreshMs.delete(key);
    }
  };

  /** 💼️ Drives a reserved job under its owning command ingress through terminal handoff so
   * subsequent commands observe its commit and completion in actor order. */
  const commitReservedToolJobWhileSerialized = async (instanceId: number, actorId: string, activation:JobActivation, job: bigint, kind: string, input: Uint8Array, port: EffectDocumentPort | undefined, invocation: boolean): Promise<void> => {
    const key = jobKey(activation,job);
    if (drivingJobs.has(key) || finishedReservedJobs.has(key)) return;
    const live = (): boolean => { if(state.disposing || closingInstances.has(instanceId) || actorIdByInstance.get(instanceId) !== actorId)return false; try{activation.assertActive();return true;}catch{return false;} };
    if (!live()) return;
    drivingJobs.add(key);
    try {
      beginIsolatedJobDrive();
      await shardClient.startJob(activation, job, kind, input);
      runningJobs.add(key);
      while (live()) {
        const batch = isolatedJobStepsPerSerializedAdmission(PLUGIN_JOB_STEPS_PER_YIELD);
        for (let i = 0; i < batch && live(); i += 1) {
          await drainIngressBoundaryRunsV1(actorId);
          const outcome = await shardClient.stepJob(activation, job, jobStepBudget);
          if (outcome.status === "running") continue;
          runningJobs.delete(key);
          finishedReservedJobs.add(key);
          if (live()) await deliverJobCompletionTurn(instanceId, actorId, activation, job, outcome, port, invocation, true);
          return;
        }
        await yieldPluginUiContinuation();
      }
    } finally {
      endIsolatedJobDrive();
      releaseSpawnedJob(instanceId, activation, job);
      drivingJobs.delete(key);
    }
  };
  const commitReservedToolSpawnsWhileSerialized = async (instanceId: number, actorId: string, effects: readonly WireVariant[], port: EffectDocumentPort | undefined, activation:JobActivation): Promise<void> => {
    for (const effect of effects) {
      if (effect.tag !== "spawn-job") continue;
      const value = effect.val as { job?: unknown; kind?: unknown; input?: unknown } | undefined;
      if (typeof value?.job !== "bigint" || value.kind !== FRAMEWORK_RESERVED_JOB_KIND) continue;
      await commitReservedToolJobWhileSerialized(instanceId, actorId, activation, value.job, value.kind, coerceWireBytes(value.input), port, true);
    }
  };

  const driveReservedToolJob = async (instanceId: number, actorId: string, activation:JobActivation, job: bigint, kind: string, input: Uint8Array): Promise<void> => {
    try {
      await serializeCommandIngressForActor(actorId, async () => {
        const turn = documentBindings.get(instanceId)?.port.acquireTurn();
        try { await commitReservedToolJobWhileSerialized(instanceId, actorId, activation, job, kind, input, turn ?? undefined, false); }
        finally { turn?.release(); }
      });
    } catch (error) {
      turnOutcomes.push({ instanceId, error });
    }
  };

    /** 🚦 The one choke point every consumer of a turn's `effects` passes through: backbone
   * `send-message`s go to the document port (a caller that queued before the document was bound passes the port bound since), `spawn-job`/`cancel-job` go to {@link driveSpawnedJob}
   * (they are host WORK, never a `requestedEffects` entry for `applyHostEffects` to branch on), and
   * everything else is returned for the caller's own shell-frame/leftover split. */
  const routeHostEffects = (instanceId: number, effects: readonly WireVariant[], port: EffectDocumentPort | undefined, route = "other", activation?:JobActivation): WireVariant[] => effects.filter(effect => {
    if(effect.tag==="load-operation-document"){
      const observed=wireHostEffect(effect),token=observed.operationOrigin;if(!token||token.receiver!==instanceId)throw Error("host-effect.foreign-receiver");
      const friendly=wireEffectToFriendly(effect);if(friendly===null)throw Error("host-effect.unsupported");const owner=hostOwner(instanceId);if(owner.ledger.claim(hostEffectKey(token)))scope.unsolicitedHostEffects.publish(instanceId,[friendly]);return false;
    }
    if (effect.tag === "spawn-job") {
      const value = effect.val as { job?: unknown; kind?: unknown; input?: unknown } | undefined;
      if (typeof value?.job !== "bigint" || typeof value.kind !== "string") throw new Error("plugin.spawn-job-authority-invalid");
      const actorId = requireActorId(instanceId);
      if(!activation || activation.actorId!==actorId)throw new Error("plugin.spawn-job-authority-invalid");
      activation.assertActive();
      if (drivingJobs.has(jobKey(activation,value.job)) || finishedReservedJobs.has(jobKey(activation,value.job))) return false;
      const input = coerceWireBytes(value.input);
      const drive = value.kind === FRAMEWORK_RESERVED_JOB_KIND
        ? driveReservedToolJob(instanceId, actorId, activation, value.job, value.kind, input)
        : driveSpawnedJob(instanceId, actorId, activation, value.job, value.kind, input);
      if (value.kind === FRAMEWORK_RESERVED_JOB_KIND) pendingReservedJobDrives.push(drive);
      else void drive;
      return false;
    }
    if (effect.tag === "cancel-job") {
      const value = effect.val as { job?: unknown } | undefined;
      if (typeof value?.job !== "bigint") throw new Error("plugin.cancel-job-authority-invalid");
      if(!activation || activation.actorId!==requireActorId(instanceId))throw new Error("plugin.cancel-job-authority-invalid");
      activation.assertActive();
      cancelSpawnedJob(instanceId, activation, value.job);
      return false;
    }
    if (isGuestBlobEffect(effect) && scope.guestBlobs.serve) {
      scope.guestBlobs.serve(instanceId, effect);
      return false;
    }
    if (isLinkedReadEffect(effect) && scope.linkedReads.serve) {
      scope.linkedReads.serve(instanceId, effect);
      return false;
    }
    const value = effect.val as { target?: WireVariant; payload?: unknown } | undefined;
    if (effect.tag !== "send-message" || value?.target?.tag !== "backbone") return true;
    if (!port) throw new Error("actor-document-port.unbound");
    if (value.target.val !== port.uri) throw new Error("actor-document-port.foreign-uri");
    if (!port.send(port.uri, documentPortHotBytes(value.payload))) throw new Error(`actor-document-port.retired:${route}:${port.sendRefusal() ?? "unknown"}`);
    return false;
  });
  return { routeHostEffects, deliverTimer, publishOpeningTurn, publishBackgroundTurn, flushReservedJobDrives, commitReservedToolSpawnsWhileSerialized, subscribeSpawnedJobProgress,registerHostCancellation,retireHostDocumentEffects,adoptHostDocumentEffect,hostDocumentCancellationSignal,hostOwner };
}

/** 🛑️ The framework command that stops one running operation by its exact identity. */
const OPERATION_CANCELLATION_ACTION_ID = "cancelTypedOperation";

/** 🚚️ Phase 7 of {@link loadPluginModule}: the queued command turn and the typed-operation continuation drain. */
export function createTurnPump(scope: PluginHandleScope, instances: ReturnType<typeof createInstanceTable>, ui: ReturnType<typeof createRetainedUiIntake>, jobs: ReturnType<typeof createSpawnedJobDriver>) {
  const { pluginId, shardClient, state, closingInstances, actorIdByInstance, documentBindings, turnOutcomes } = scope;
  const { requireActorId, submitTurn } = instances;
  const { acceptUiPatches } = ui;
  const { routeHostEffects, flushReservedJobDrives, commitReservedToolSpawnsWhileSerialized } = jobs;
  const acknowledgeHostDocumentOutcome=async(instanceId:number,bytes:Uint8Array):Promise<boolean>=>{
    const receipt=decodeHostReceipt(bytes);if(!receipt||receipt.receiver!==instanceId)throw Error("host-receipt.invalid");
    const owner=jobs.hostOwner(instanceId),key=hostEffectKey(receipt);if(!owner.ledger.has(key))throw Error("host-receipt.unowned");
    return serializeCommandIngressForActor(owner.actorId,()=>withTypedOperationCall(owner.actorId,`host-receipt#${instanceId}`,async call=>{
      owner.activation.assertActive();if(owner.ledger.settled(key))return true;
      const event:ShardEventEnvelope={kind:"message",payload:{source:{tag:"shell",val:instanceId},payload:Array.from(bytes)}};
      let next:readonly ShardEventEnvelope[]=[event],receiptAckPending=false,matched=false;
      for(let step=0;step<PLUGIN_UI_CONTINUATION_LIMIT;step++){
        const delivered=await submitTurn(owner.actorId,next,{activation:owner.activation});owner.activation.assertActive();
        const accepted=await acceptUiPatches(instanceId,delivered),observed=[delivered,...accepted.turns];
        for(const turn of observed)await call.accept(turn.effects);
        const pages=observed.flatMap(turn=>turn.effects.flatMap(effect=>{const page=typedOperationResult(effect);return page?.lane===TYPED_OPERATION_LANE_HOST_CANCEL&&hostReceiptMatchesV1(bytes,page.payload)?[page]:[]}));
        const effects=consumeTypedOperationEffects(observed.flatMap(turn=>turn.effects),call),documentTurn=documentBindings.get(instanceId)?.port.acquireTurn();
        try{jobs.publishBackgroundTurn(instanceId,effects,documentTurn??undefined,"job-completion",false,owner.activation);}finally{documentTurn?.release();}
        owner.activation.assertActive();if(receiptAckPending){owner.ledger.settle(key);matched=true;receiptAckPending=false;}
        const receiptAck=!matched?pages[0]?.acknowledgement:undefined;
        next=[...accepted.acknowledgements,...observed.flatMap(typedOperationAcknowledgements),...receiptAck?[receiptAck]:[]];receiptAckPending=receiptAck!==undefined;
        if(!next.length){if(wireTurnStatusTag(delivered.status)==="more-work")void drainTypedOperations(instanceId);return matched;}
      }
      throw Error("host-receipt.acknowledgement-limit");
    },false));
  };
  const cancelsRunningOperation = (actionId: string | null): boolean => actionId === OPERATION_CANCELLATION_ACTION_ID;
  const runCommandIngress = <T>(actorId: string, run: () => Promise<T>, lane: "Interactive" | "Background", order: number | undefined, beside: boolean): Promise<T> => (beside ? runBesideCommandIngressV1(actorId, run, () => wakeCommandIngressContinuationV1(actorId)) : null) ?? serializeCommandIngressForActor(actorId, run, lane, order);
  /** 🔀️ The real turn-submission body `enqueue` used to run synchronously inline and return — now
   * run fire-and-forget from `enqueue`, pushing its settlement onto {@link turnOutcomes} instead of
   * resolving a caller's promise directly (a caller's own promise now lives one layer up, in
   * `AppChannelClient.sendCommand`, correlated against this broadcast). A turn-submission failure
   * (NOT an `AppFrame::Error` — that is still an ordinary decoded frame) becomes an `error`-shaped
   * outcome rather than an uncaught rejection, since nothing here awaits this function's own promise.
   * `dispatch?.order` (the ledger's causal key, see {@link serializeCommandIngressForActor}) is the
   * only thing that steers WHERE in the actor's ingress queue this turn lands.
   * The natural import's signal stops new command crossings after the current turn's patch receipts
   * settle. Its fresh owner's lifecycle close then retires the retained guest command. */
  const runQueuedTurn = async (instanceId: number, events: readonly Uint8Array[], dispatch?: PluginDispatchHintV1, queuedImportSignal?: AbortSignal): Promise<void> => {
    const documentTurn: { port: ReturnType<ActorDocumentMessagePortV1["acquireTurn"]> } = { port: null };
    let exportTiming: { operation: string; started: number; admitted?: number; settling?: number; settled?: number } | undefined;
    try {
      const actorId = requireActorId(instanceId);
      const activation = shardClient.captureActorActivation(actorId);
      documentTurn.port = documentBindings.get(instanceId)?.port.acquireTurn() ?? null;
      const inspected = inspectEncodedAppCommand(events);
      if (inspected.operation === "SubmitMediaExport" || inspected.operation === "PollMediaExport") exportTiming = { operation: inspected.operation, started: performance.now() };
      const importSignal = inspected.mediaIn ? queuedImportSignal : undefined;
      let stage = "queued behind the actor's ingress lane";
      let progress: CommandStallProgressV1 | undefined;
      let workUnits = 0;
      const result = await withTypedOperationCall(actorId, `command#${instanceId}`, (call) => runCommandIngress(actorId, () => commandStallWatch.watch({ actorId, programId: pluginId, commandId: inspected.actionId, operation: inspected.operation, stage: () => stage, progress: () => progress }, async (): Promise<WireTurnResult> => {
        if (exportTiming) exportTiming.admitted = performance.now();
        activation.assertActive();
        documentTurn.port ??= documentBindings.get(instanceId)?.port.acquireTurn() ?? null;
        importSignal?.throwIfAborted();
        const results: WireTurnResult[] = [];
        let acknowledgements: readonly ShardEventEnvelope[] = [];
        const acceptTurn = async (turn: WireTurnResult): Promise<void> => {
          results.push(turn);
          const accepted = await acceptUiPatches(instanceId, turn);
          results.push(...accepted.turns);
          acknowledgements = [...accepted.acknowledgements, ...typedOperationAcknowledgements(turn), ...accepted.turns.flatMap(typedOperationAcknowledgements)];
        };
        const cancelImportAtBoundary = async (): Promise<void> => {
          let consumed = 0;
          let deferred = results.at(-1)?.deferredEvents ?? 0;
          for (let step = 0; ; step += 1) {
            while (consumed < results.length) await call.accept(results[consumed++]!.effects);
            if (acknowledgements.length === 0 && deferred === 0) break;
            if (step >= PLUGIN_UI_CONTINUATION_LIMIT) throw new Error("natural-file.import-acknowledgement-stalled");
            const receipt = await submitTurn(actorId, acknowledgements, { activation });
            deferred = receipt.deferredEvents ?? 0;
            await acceptTurn(receipt);
          }
          importSignal?.throwIfAborted();
        };
        for (let commandIndex = 0; commandIndex < events.length; commandIndex += 1) {
          state.eventSeq += 1;
          // ⏱️ The reactor keeps the command while it makes progress (a slow example load + evaluation takes many slices), so the turn-count ceiling is a floor; a guest still answering `more-work` is never cut by a clock (`commandIngressDrainContinuesV1`), only completed, faulted or cancelled.
          const pages = createShardCommandIngressPages({
            owner: BigInt(instanceId),
            generation: 1n,
            commandIndex,
            commandCount: events.length,
            instance: instanceId,
            seq: BigInt(state.eventSeq),
            command: events[commandIndex]!,
          });
          const crossingStartedMs = performance.now();
        const pageWall = createNoProgressWatchV1(() => performance.now(), COMMAND_INGRESS_IDLE_WALL_MS);
          const observedStatuses = new Set<string>();
          let collected = results.length;
          const foldIngress = (): string | undefined => {
            let folded: string | undefined;
            for (const turn of results.slice(collected)) {
              const tag = turn.commandIngress?.tag;
              observedStatuses.add(tag ?? "missing");
              if (tag === "command-complete" || tag === "fault" || tag === "backpressure" || folded === undefined) folded = tag;
            }
            compactAcknowledgedTurns(results, collected);
            collected = results.length;
            return folded;
          };
          let terminal: string | undefined;
          let idleRefusals = 0;
          let offeredStatus = "";
          for (let pageIndex = 0; pageIndex < pages.length;) {
            if (importSignal?.aborted) await cancelImportAtBoundary();
            if (pageWall.observe(false) !== undefined) throw new Error(`plugin ${pluginId}: command ingress plugin.command-page-stalled: page ${pageIndex}/${pages.length} stayed refused (action=${inspected.actionId ?? "none"})`);
            stage = `offering ingress page ${pageIndex + 1}/${pages.length}${offeredStatus}`;
            const offered = await submitTurn(actorId, acknowledgements, { commandPage: pages[pageIndex]!, activation });
            await acceptTurn(offered);
            if (importSignal?.aborted) await cancelImportAtBoundary();
            terminal = foldIngress();
            // 🚦️ A refused page is NOT consumed: the guest keeps its assembly at the pages it admitted, so offer the SAME page again (the native driver's `CommandBatchDriver::observe` does the same) instead of moving on and tripping `plugin.command-page-order`.
            const deferred = offered.deferredEvents ?? 0;
            if (deferred > 0 || terminal === "backpressure") {
              const actorStatus = wireTurnStatusTag(offered.status);
              offeredStatus = ` (receipt ${offered.commandIngress?.tag ?? "none"}, settled ${terminal ?? "none"}, deferred events ${deferred}, actor ${actorStatus})`;
              idleRefusals = terminal === "backpressure" && deferred === 0 && actorStatus === "idle" ? idleRefusals + 1 : 0;
              if (idleRefusals >= PAGE_IDLE_REFUSAL_LIMIT) throw new Error(`plugin ${pluginId}: command ingress plugin.command-page-refused: the reactor answered backpressure while idle ${idleRefusals} times in a row for page ${pageIndex}/${pages.length} (action=${inspected.actionId ?? "none"}); it owns no command and has no work, so its retained stock cannot fund the page`);
              await yieldPluginUiContinuation();
              continue;
            }
            if (terminal !== "page-accepted") break;
            offeredStatus = "";
            pageIndex += 1;
            progress = { phase: "pages", done: pageIndex, total: pages.length };
          }
          const COMMAND_CONTINUATION_PAUSE_MS = 25;
          const COMMAND_CONTINUATION_BACKOFF_MAX_MS = 250;
          const COMMAND_CONTINUATION_BURST_MS = 15_000;
          let lastObservableMs = performance.now();
          const noProgress = createNoProgressWatchV1(() => performance.now());
          const ceiling = commandIngressContinuationCeilingV1(pages.length);
          let lastTurnStatus = wireTurnStatusTag(results.at(-1)?.status);
          let continuations = 0;
          for (; commandIngressDrainContinuesV1(terminal, lastTurnStatus, continuations, ceiling, performance.now() - crossingStartedMs); continuations += 1) {
            if (terminal === "fault") {
              const display = commandIngressFaultDisplay(results.at(-1)?.commandIngress);
              if (isCommandStalledFaultV1(display)) throw new Error(commandStalledMessageV1(pluginId, inspected.operation));
              throw commandIngressFaultError(pluginId, display);
            }
            // 🚦️ backpressure is the guest asking for another turn (its slice ended or its single ingress owner is still assembling); the owner is retained, so keep draining within the ceiling instead of failing the command.
            if (commandIngressUnownedV1(terminal, lastTurnStatus)) break;
            // ⏳️ every guest turn pays a fixed ~4 KB / 12 items of lifetime grant (origin refresh), so a retained command that cannot advance must not be re-asked at millisecond cadence.
            // 🚥️ A turn that reports `more-work` has work ready, and a fixed 25 ms sleep capped a retained command at 40 turns/s (a hidden tab throttles timer chains to one tick a second), so it re-enters on the next macrotask. The guest advances a large command internally in small slices that show nothing in the result, so a command that answers `more-work` without anything observable (no effects, patches, presence, receipt, acknowledgement or ingress change) keeps that cadence for `COMMAND_CONTINUATION_BURST_MS`, then backs off 25 ms doubling up to 250 ms so a command that cannot advance does not spin.
            const quietMs = performance.now() - lastObservableMs;
            if (lastTurnStatus === "more-work" && quietMs < COMMAND_CONTINUATION_BURST_MS) await yieldPluginUiContinuation();
            else await waitForCommandIngressContinuationV1(actorId, lastTurnStatus === "more-work" ? Math.min(COMMAND_CONTINUATION_BACKOFF_MAX_MS, COMMAND_CONTINUATION_PAUSE_MS * 2 ** Math.min(4, Math.floor((quietMs - COMMAND_CONTINUATION_BURST_MS) / 5_000))) : COMMAND_CONTINUATION_PAUSE_MS);
            await drainIngressBoundaryRunsV1(actorId);
            if (importSignal?.aborted) await cancelImportAtBoundary();
            stage = `continuation ${continuations + 1}/${ceiling} (guest status ${lastTurnStatus}, ingress ${terminal ?? "none"}, ${acknowledgements.length} acknowledgements pending)`;
            const continued = await submitTurn(actorId, acknowledgements, { activation });
            workUnits += continued.fuelUsed ?? 0;
            progress = { phase: "work", done: workUnits };
            const previousIngress = terminal;
            await acceptTurn(continued);
            if (importSignal?.aborted) await cancelImportAtBoundary();
            terminal = foldIngress();
            const observable = continued.effects.length > 0 || continued.uiPatches.length > 0 || (continued.presence?.length ?? 0) > 0 || continued.lifecycleReceipt !== undefined || continued.uiPatchReceipt !== undefined || acknowledgements.length > 0 || terminal !== previousIngress || (continued.deferredEvents ?? 0) > 0;
            if (observable) lastObservableMs = performance.now();
            const quietBoundReached = noProgress.observe(observable);
            if (quietBoundReached !== undefined && wireTurnStatusTag(continued.status) === "more-work" && terminal !== "command-complete") throw new Error(commandNoProgressMessageV1(pluginId, inspected.operation, stage, quietBoundReached));
            lastTurnStatus = wireTurnStatusTag(continued.status);
          }
          if (terminal !== "command-complete") {
            const cause = commandIngressUnownedV1(terminal, lastTurnStatus) ? "plugin.command-ingress-unowned: the reactor retains no ingress owner for this command" : `plugin.command-ingress-stalled: the reactor still owns this command and never completed it (last status ${terminal ?? "missing"}, actor ${lastTurnStatus})`;
            throw new Error(`plugin ${pluginId}: command ingress ${cause} (action=${inspected.actionId ?? "none"}, seq=${inspected.seq ?? "none"}, pages=${pages.length}, continuations=${continuations}/${ceiling}, observed statuses: ${[...observedStatuses].join(", ")})`);
          }
        }
        if (importSignal?.aborted) await cancelImportAtBoundary();
        stage = "settling the acknowledged turns";
        let settledTurns = 0;
        if (exportTiming) exportTiming.settling = performance.now();
        const settled = await settleAcknowledgedPluginTurns(actorId, results, acknowledgements, (turn) => { stage = `settling the acknowledged turns (${++settledTurns} returned)`; return acceptUiPatches(instanceId, turn); }, activation, call);
        createStartedOperationObserverV1(instanceId, inspected.seq, ({ operationId }) => noteStartedOperationV1(instanceId, BigInt(operationId)), () => true)(settled.effects);
        importSignal?.throwIfAborted();
        await commitReservedToolSpawnsWhileSerialized(instanceId, actorId, settled.effects, documentTurn.port ?? undefined, activation);
        if (exportTiming) exportTiming.settled = performance.now();
        return settled;
      }), inspected.lane, dispatch?.order, cancelsRunningOperation(inspected.actionId)), cancelsRunningOperation(inspected.actionId) ? false : inspected.adoptsTypedOperation);
      requireActorId(instanceId);
      activation.assertActive();
      const outFrames: Uint8Array[] = [];
      const leftover: WireVariant[] = [...(pendingTurnEffects.get(instanceId) ?? [])];
      for (const effect of routeHostEffects(instanceId, result.effects, documentTurn.port ?? undefined, "command", activation)) {
        const frame = shellFrameBytes(effect, instanceId);
        if (frame) outFrames.push(frame);
        else leftover.push(effect);
      }
      const promoted = promoteShellSendMessages(instanceId, leftover, outFrames);
      const partition = partitionChannelHostEffectsV1(promoted, inspected.actionId !== null, inspected.mediaIn === true);
      if (partition.reply.length > 0) pendingTurnEffects.set(instanceId, [...partition.reply]);
      else pendingTurnEffects.delete(instanceId);
      scope.unsolicitedHostEffects.publish(instanceId, partition.unsolicited.map(wireEffectToFriendly).filter((effect) => effect !== null));
      documentTurn.port?.release();
      await flushReservedJobDrives();
      if (commandIngressNeedsReplyStampV1(outFrames.map(encodedFrameReplySequence), inspected.seq)) {
        outFrames.push(encodeAppFrame({ Done: { in_reply_to: inspected.seq! } }));
      }
      turnOutcomes.push({ instanceId, frames: outFrames });
      if (wireTurnStatusTag(result.status) === "more-work") void drainTypedOperations(instanceId);
    } catch (error) {
      turnOutcomes.push({ instanceId, error });
    } finally {
      documentTurn.port?.release();
      if (exportTiming) {
        const end = exportTiming.settled ?? performance.now();
        if (end - exportTiming.started >= 50) {
          try {
            const name = "semio.media.export.actor";
            if (performance.getEntriesByName(name, "measure").length >= 64) performance.clearMeasures(name);
            performance.measure(name, { start: exportTiming.started, end, detail: { operation: exportTiming.operation, instance: instanceId, queueMs: (exportTiming.admitted ?? end) - exportTiming.started, ingressMs: exportTiming.admitted === undefined ? 0 : (exportTiming.settling ?? end) - exportTiming.admitted, settleMs: exportTiming.settling === undefined ? 0 : end - exportTiming.settling, settled: exportTiming.settled !== undefined } });
          } catch {}
        }
      }
    }
  };

  /** 🔁️ Keeps an instance's retained typed operations advancing once NO host call is left to drive
   * them. A mounted operation returns its "started" `InvocationResult` on its very first turn and then
   * needs hundreds more reactor turns to reach its terminal result — but every turn in this file is
   * submitted by a host call, so the moment `runQueuedTurn` returns the actor simply stops, its
   * operation frozen mid-flight and its completion never published. This is the poll that replaces
   * that missing driver: one `UserVisible` continuation settle per macrotask (never a `setTimeout`
   * chain — `yieldPluginUiContinuation`'s own doc: a hidden tab throttles those to one tick a second),
   * stopping the instant the actor reports anything other than `more-work`, and re-armed by the next
   * command turn that ends `more-work` again. It shares `serializeCommandIngressForActor` with every
   * other caller, so a real command always wins the actor and this poll waits behind it. */
  const drainingInstances = new Set<number>();
  const rearmedDrains = new Set<number>();
  const drainPolls = new Map<number, number>();
  const followUps = new Map<number, number>();
  const drainSteps = new Set<() => void>();
  const drainStepped = (): void => { for (const listener of [...drainSteps]) listener(); };
  const lastPollStatus = new Map<number, string | undefined>();
  const calmAfterLoad = (instanceId: number, limit: number): Promise<boolean> => calmByPollingV1({
    poll: async () => {
      const actorId = actorIdByInstance.get(instanceId);
      if (closingInstances.has(instanceId) || actorId === undefined) return { moreWork: false };
      if (drainingInstances.has(instanceId) || commandIngressBusyV1(actorId)) return null;
      const before = drainPolls.get(instanceId) ?? 0;
      await drainTypedOperations(instanceId);
      return (drainPolls.get(instanceId) ?? 0) > before ? { moreWork: lastPollStatus.get(instanceId) === "more-work" } : null;
    },
    now: () => performance.now(),
    turn: yieldPluginUiContinuation,
    wait: (milliseconds, signal) => new Promise<void>((resolve) => {
      const finish = (): void => {
        clearTimeout(timer);
        signal.removeEventListener("abort",finish);
        resolve();
      };
      const timer = setTimeout(finish,milliseconds);
      signal.addEventListener("abort",finish,{ once:true });
    }),
  }, limit);
  const commitOrder = createCommitOrderV1({
    busy: (instanceId) => {
      const actorId = actorIdByInstance.get(instanceId);
      return !closingInstances.has(instanceId) && actorId !== undefined && (drainingInstances.has(instanceId) || commandIngressBusyV1(actorId));
    },
    polls: (instanceId) => followUps.get(instanceId) ?? 0,
    changed: () => new Promise<void>((resolve) => {
      const release = subscribeCommandIngressReleaseV1(() => done());
      const done = (): void => { release(); drainSteps.delete(done); resolve(); };
      drainSteps.add(done);
    }),
    turn: yieldPluginUiContinuation,
  });
  const drainTypedOperations = async (instanceId: number): Promise<void> => {
    const live = (): boolean => !state.disposing && !closingInstances.has(instanceId) && actorIdByInstance.has(instanceId);
    if (!live()) return;
    if (drainingInstances.has(instanceId)) { rearmedDrains.add(instanceId); return; }
    drainingInstances.add(instanceId);
    let pollActivation: ReturnType<typeof shardClient.captureActorActivation> | undefined;
    const noProgress = createNoProgressWatchV1(() => performance.now());
    let polls = 0;
    let patched = false;
    let previousPoll: Parameters<typeof drainPollLaneV1>[0];
    try {
      do {
        rearmedDrains.delete(instanceId);
        await drainTypedOperationBatches(PLUGIN_OPERATION_DRAIN_BUDGET, live, async () => {
          const actorId = requireActorId(instanceId);
          const activation = shardClient.captureActorActivation(actorId);
          pollActivation = activation;
          const documentPort = documentBindings.get(instanceId)?.port;
          const lane = drainPollLaneV1(previousPoll);
          let elapsedMs = 0;
          const settled = await withTypedOperationCall(actorId, `operation-drain#${instanceId}`, (call) =>
            serializeCommandIngressForActor(actorId, async () => {
              activation.assertActive();
              const asked = performance.now();
              const turn = await submitTurn(actorId, [], { lane, activation });
              elapsedMs = performance.now() - asked;
              return settlePluginTurn(actorId, turn, lane, new Set(), (turn) => { patched ||= turn.uiPatches.length > 0; return acceptUiPatches(instanceId, turn); }, false, activation, call);
            }, lane), false,
          );
          const frames: Uint8Array[] = [];
          const leftover = pendingCompletionEffects.get(instanceId) ?? [];
          for (const effect of routeHostEffects(instanceId, settled.effects, documentPort ?? documentBindings.get(instanceId)?.port, "other", activation)) {
            const frame = shellFrameBytes(effect, instanceId);
            if (frame) frames.push(frame);
            else leftover.push(effect);
          }
          if (leftover.length > PLUGIN_OPERATION_EFFECT_CAPACITY) throw new Error(`typed-operation host effects for instance ${instanceId} exceeded their ${PLUGIN_OPERATION_EFFECT_CAPACITY}-entry authority`);
        pendingCompletionEffects.set(instanceId, leftover);
          if (frames.length > 0) turnOutcomes.push({ instanceId, frames });
          drainPolls.set(instanceId, (drainPolls.get(instanceId) ?? 0) + 1);
          lastPollStatus.set(instanceId, wireTurnStatusTag(settled.status));
          drainStepped();
          polls += 1;
          previousPoll = { moreWork: wireTurnStatusTag(settled.status) === "more-work", carried: patched || settled.effects.length > 0 };
          followUps.set(instanceId, (followUps.get(instanceId) ?? 0) + followUpUnitsV1(previousPoll.carried, elapsedMs, DEFAULT_SHARD_BUDGET.wallMs));
          const quietBoundReached = noProgress.observe(patched || settled.effects.length > 0);
          patched = false;
          if (quietBoundReached !== undefined && wireTurnStatusTag(settled.status) === "more-work") throw new SemioFaultError({ origin: "plugin", code: "plugin.command-no-progress", severity: "error", message: commandNoProgressMessageV1(actorId, "operation drain", `drain turn ${polls}`, quietBoundReached), scope: {}, retryable: true });
          return { status: settled.status, nextWake: settled.nextWake };
        }, yieldPluginUiContinuation);
      } while (rearmedDrains.has(instanceId) && live());
    } catch (error) {
      if (error instanceof SemioFaultError) publishOperationFault(instanceId, error);
      else if (error instanceof Error && pollActivation && live() &&
        actorIdByInstance.get(instanceId) === pollActivation.actorId &&
        shardClient.takeTerminalActorFailure(error, pollActivation)) {
        publishOperationFault(instanceId, new SemioFaultError({
          origin: "plugin", code: "actor.poll.failed", severity: "error", message: error.message, scope: {}, retryable: false,
        }));
      }
      turnOutcomes.push({ instanceId, error });
    } finally {
      drainingInstances.delete(instanceId);
      drainStepped();
      rearmedDrains.delete(instanceId);
    }
  };

  /** 🧺️ Settles the turns of one paged ingress: acknowledgements, spawned work, host effects and frames. */
  const settleIngressTurns = async (instanceId: number, actorId: string, turns: WireTurnResult[], acks: readonly ShardEventEnvelope[], documentTurn: NonNullable<ReturnType<ActorDocumentMessagePortV1["acquireTurn"]>> | undefined, activation: ReturnType<typeof shardClient.captureActorActivation>, call: TypedOperationCall | undefined): Promise<void> => {
    const settled = await settleAcknowledgedPluginTurns(actorId, turns, acks, (turn) => acceptUiPatches(instanceId, turn), activation, call);
    await commitReservedToolSpawnsWhileSerialized(instanceId, actorId, settled.effects, documentTurn, activation);
    const frames: Uint8Array[] = [];
    const pending: WireVariant[] = [...pendingTurnEffects.get(instanceId) ?? []];
    for (const effect of routeHostEffects(instanceId, settled.effects, documentTurn, "other", activation)) {
      const frame = shellFrameBytes(effect, instanceId);
      if (frame) frames.push(frame);
      else pending.push(effect);
    }
    if (pending.length > PLUGIN_OPERATION_EFFECT_CAPACITY) throw new Error("paged-ingress.effect-capacity");
    pendingTurnEffects.set(instanceId, promoteShellSendMessages(instanceId, pending, frames));
    if (frames.length > 0) turnOutcomes.push({ instanceId, frames });
    if (wireTurnStatusTag(settled.status) === "more-work") void drainTypedOperations(instanceId);
  };

  /** 📚️ Holds the instance's command lane for one natural source transfer. */
  const holdNaturalSourceLane = <T,>(instanceId: number, run: (lane: NaturalSourceLaneV1) => Promise<T>): Promise<T> => {
    const actorId = requireActorId(instanceId);
    const activation = shardClient.captureActorActivation(actorId);
    if (!Number.isSafeInteger(state.eventSeq + 1)) throw new Error("natural-source.sequence");
    const seq = BigInt(++state.eventSeq);
    return withTypedOperationCall(actorId, `natural-source#${instanceId}:${seq}`, (call) => serializeCommandIngressForActor(actorId, () => run({
      seq,
      watch: (observe) => watchPluginTurnIngressV1(actorId, observe),
      turn: async (events, commandPage) => {
        const turn = await submitTurn(actorId, events, { commandPage, activation, lane: "UserVisible" });
        const accepted = await acceptUiPatches(instanceId, turn);
        const observed = [turn, ...accepted.turns];
        const failure = observed.find((value) => value.commandIngress?.tag === "fault");
        if (failure) throw new Error(commandIngressFaultDisplay(failure.commandIngress));
        return { observed, acknowledgements: [...accepted.acknowledgements, ...observed.flatMap(typedOperationAcknowledgements)] };
      },
      settle: async (turns, acks) => {
        if (!state.disposing && !closingInstances.has(instanceId)) await settleIngressTurns(instanceId, actorId, turns, acks, undefined, activation, call);
      },
    }), "UserVisible"));
  };

  const openOriginalMediaIngress = (instanceId: number, issued: unknown) => {
    const request = originalMediaRequest(issued, instanceId);
    const actorId = requireActorId(instanceId);
    const activation = shardClient.captureActorActivation(actorId);
    const binding = documentBindings.get(instanceId);
    const scopedDocument = binding?.port.owner.scope?.documentId;
    if (scopedDocument !== undefined && scopedDocument !== request.loan.documentId) throw new Error("original-media.wrong-document");
    if (!Number.isSafeInteger(state.eventSeq + 1)) throw new Error("original-media.sequence");
    const seq = BigInt(++state.eventSeq);
    const retired = () => {
      if (state.disposing || closingInstances.has(instanceId) || actorIdByInstance.get(instanceId) !== actorId) return true;
      try { activation.assertActive(); return false; } catch { return true; }
    };
    const current = () => !retired() && documentBindings.get(instanceId) === binding && !binding?.port.closing;
    let call: TypedOperationCall | undefined;
    let documentTurn: ReturnType<ActorDocumentMessagePortV1["acquireTurn"]> = null;
    const results: WireTurnResult[] = [];
    let acknowledgements: readonly ShardEventEnvelope[] = [];
    const settle = async () => {
      if (results.length === 0) return;
      const turns = results.splice(0);
      const acks = acknowledgements;
      acknowledgements = [];
      await settleIngressTurns(instanceId, actorId, turns, acks, documentTurn ?? undefined, activation, call);
    };
    return createOriginalMediaExchange(request, BigInt(instanceId), seq, {
      current,
      retired,
      assertOriginalActivation: () => activation.assertActive(),
      serialize: (run) => withTypedOperationCall(actorId, `original-media#${instanceId}:${seq}`, owned =>
        serializeCommandIngressForActor(actorId, () => withOriginalMediaDocumentTurnV1(binding?.port, async (turn) => {
          call = owned;
          documentTurn = turn;
          try { return await run(); }
          finally {
            try { if (!retired()) await settle(); }
            finally { documentTurn = null; call = undefined; }
          }
        }))).then(async (answer) => { await flushReservedJobDrives(); return answer; }),
      turn: async (crossing) => {
        const turn = await submitTurn(actorId, [...acknowledgements, ...(crossing?.events ?? [])], { commandPage: crossing?.page, activation });
        const accepted = await acceptUiPatches(instanceId, turn);
        const observations = [turn, ...accepted.turns];
        const failure = observations.find((value) => value.commandIngress?.tag === "fault");
        const ingress = observations.findLast((value) => value.commandIngress?.tag === "original-media-ack" || value.commandIngress?.tag === "backpressure")?.commandIngress;
        const collected = results.length;
        results.push(...observations);
        compactAcknowledgedTurns(results, collected);
        acknowledgements = [...accepted.acknowledgements, ...observations.flatMap(typedOperationAcknowledgements)];
        if (failure) throw new Error(commandIngressFaultDisplay(failure.commandIngress));
        return { ingress, deferredEvents: turn.deferredEvents };
      },
      settle,
      yieldTurn: yieldPluginUiContinuation,
      now: () => performance.now(),
    });
  };
  return { calmAfterLoad, commitOrder, runQueuedTurn, drainTypedOperations, holdNaturalSourceLane, openOriginalMediaIngress,acknowledgeHostDocumentOutcome };
}
//#endregion 🔖️plugin-runtime
