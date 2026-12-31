import { serializeWgpuCommandIngressV1 } from "../../📥️natural-action-lane/📡️ingress.ts";
import { createWgpuNaturalLaneV1 } from "../../📥️natural-action-lane/⚙️driver.ts";
import { createWgpuNaturalLaneOwnerV1, wgpuNaturalBackgroundLiveV1 } from "../../📥️natural-action-lane/🟦️.ts";
import type { ShardActorActivationLease } from "@semio-tech/framework-actor/shard-client";
import { offerWgpuLinkedRead } from "../../🔗️linked-read/🟦️.ts";
/** 🖼️ The serialized surface render, the spawned job and typed operation drains and the queued turn driver.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | loadPluginModule}: each function builds one group of the handle's closure state and helpers and returns them for the later groups. */
import { FRAMEWORK_RESERVED_JOB_KIND, createTurnOutcomeBroadcast, type Effect, type PluginDispatchHintV1, type PluginWasmHandle as KernelPluginWasmHandle, type SpawnedJobCompletion, type TurnOutcome } from "@semio-tech/framework";
import { decodeAppFrame } from "@semio-tech/framework/app-channel";
import { encodePackValue } from "@semio-tech/framework/packs";
import { stashOperationProgress, stashOperationPublication, WGPU_TYPED_OPERATION_DRAIN_BUDGET, WGPU_TYPED_OPERATION_EFFECT_CAPACITY, WGPU_TYPED_OPERATION_SETTLE_LIMIT, WgpuTypedOperationDrive } from "../../🧾️typed-operations-and-handle/🟦️.ts";
import { admitSpawnedJob, declareWgpuBootSubphase, forgetSpawnedJobs, leftoverFriendlyEffects, pendingTurnEffects, registerIsolatedJobCancellation, shellFrameAnswersACaller, stashLeftoverHostEffects, takeSpawnedJobs, WGPU_SPAWNED_JOB_ROUNDS, wgpuHostEffect, type WgpuSpawnedJobDrain } from "../../🎛️contributions-and-effects/🟦️.ts";
import { getShardClient, serializeWgpuActorCall, submitTurn } from "../../🧵️shard-and-actor-calls/🟦️.ts";
import { RETAINED_DOCUMENT_OPPORTUNITIES, type WgpuOwnedUiProjection, yieldWgpuUi } from "../../🍽️ui-intake-and-route/🟦️.ts";
import { wgpuDocumentEffectHandoffs } from "../../📥️operation-document-load/🟦️.ts";
import { coerceTurnResult, drainTypedOperationBatches, shellFrameBytes, TYPED_OPERATION_LANE_HOST_CANCEL, type TypedOperationAckEvent, typedOperationResult, type WireTurnResult, type WireVariant } from "../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import { decodeHostProgress, decodeHostReceipt, HostEffectLedger, hostEffectKey, hostReceiptMatchesV1, type HostEffectToken } from "../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📨️host-receipt/🟦️.ts";
import { wgpuAttributedDocumentEffectV1, type WgpuAttributedDocumentEffect } from "./attributed-document-effect.ts";
import { driveSpawnedJob, spawnedJobCompletedEvent, type SpawnedJobPort } from "../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🧵️spawned-job/🟦️.ts";
import { createShardCommandIngressPages } from "@semio-tech/framework-actor/shard-client/wire";
import { DEFAULT_SHARD_BUDGET } from "@semio-tech/framework-actor/shard-runtime";
import type { createInstanceBookkeeping } from "../🪪️descriptor-and-instance-state/🟦️.ts";

/** 🔔️ Wakes the owning renderer only for a newly committed body revision. */
export function publishBackgroundRevisionV1(instanceId: number, before: number, after: number, live: boolean, publish: typeof stashOperationPublication, wake: () => void): void {
  if (!live || after <= before) return;
  publish(instanceId, { completed: false, uiScope: { kind: "full" } });
  wake();
}

/** 🧵️ Cooperatively drives an isolated job while releasing its actor between steps. */
export async function runIsolatedSpawnedJob({ job, kind, input, port, live, serialize, yieldTurn, onAdmission }: { readonly job: bigint; readonly kind: string; readonly input: Uint8Array; readonly port: SpawnedJobPort; readonly live: () => boolean; readonly serialize: <T>(work: () => Promise<T>) => Promise<T>; readonly yieldTurn: () => Promise<void>; readonly onAdmission?: () => Promise<void> }): Promise<SpawnedJobCompletion> {
  const check = () => { if (!live()) throw new Error("wgpu-job.owner-retired"); };
  return driveSpawnedJob({ job, kind, input, port: {
    startJob: (id, name, bytes) => serialize(async () => { check(); await port.startJob(id, name, bytes); }),
    stepJob: (id, budget) => serialize(async () => { check(); return port.stepJob(id, budget); }),
    cancelJob: (id) => serialize(async () => { await port.cancelJob?.(id); }),
  }, continueAfterAdmission: async () => { await yieldTurn(); check(); await onAdmission?.(); check(); } });
}

/** 🎨️ Renders one surface through the owned ui route inside the actor chain. */
export function createRenderSurface({ requireActorId, requireUiRoute, executeFor, uiRouteByInstance, drainTypedOperations }: Pick<ReturnType<typeof createInstanceBookkeeping>, "requireActorId" | "requireUiRoute" | "executeFor" | "uiRouteByInstance"> & { readonly drainTypedOperations: (instanceId: number) => void }) {
  const renderSurface = (instanceId: number, surfaceId: string, bodyKey: string, viewState: unknown): Promise<WgpuOwnedUiProjection> =>
    serializeWgpuActorCall(requireActorId(instanceId), () => renderSurfaceSerialized(instanceId, surfaceId, bodyKey, viewState));
  const renderSurfaceSerialized = async (instanceId: number, surfaceId: string, bodyKey: string, viewState: unknown): Promise<WgpuOwnedUiProjection> => {
    const actorId = requireActorId(instanceId);
    const route = requireUiRoute(instanceId);
    route.trackBodySurface?.(surfaceId);
    const execute = executeFor(actorId);
    const turns: WireTurnResult[] = [];
    const pairs = (pendingTurnEffects.get(instanceId) ?? []).map((wire) => ({ wire, friendly: wgpuHostEffect(wire) }));
    const carried = pairs.flatMap(({ friendly }) => friendly === null ? [] : [friendly]);
    const handoff = wgpuDocumentEffectHandoffs.hold(instanceId, carried);
    pendingTurnEffects.delete(instanceId);
    const phase = declareWgpuBootSubphase(`shell-boot:render:${surfaceId}`);
    let delivered = false;
    let spawnedJobs = false;
    try {
      let current = await submitTurn(actorId, [{ kind: "surface-visible", payload: { surface: { instance: instanceId, surface: surfaceId }, bodyKey, viewState: encodePackValue(viewState) } }]);
      turns.push(current);
      for (let opportunity = 0; opportunity < RETAINED_DOCUMENT_OPPORTUNITIES; opportunity += 1) {
        const accepted = await route.accept(current, execute);
        turns.push(...accepted);
        requireActorId(instanceId);
        if (uiRouteByInstance.get(instanceId) !== route) throw new Error("wgpu-ui.owner-replaced");
        const projected = await route.project(surfaceId);
        const effects = leftoverFriendlyEffects(instanceId, turns);
        spawnedJobs ||= turns.some((turn) => turn.effects.some((effect) => effect.tag === "spawn-job"));
        if (projected) { const kept = handoff.take(); delivered = true; return { ...projected, effects: [...kept, ...effects] }; }
        const status = typeof current.status === "string" ? current.status : current.status && typeof current.status === "object" && "tag" in current.status ? String((current.status as { readonly tag?: unknown }).tag ?? "") : "";
        if (status.replace(/([a-z])([A-Z])/g, "$1-$2").toLowerCase() !== "more-work") throw new Error(`wgpu-ui.surface-not-published:${surfaceId}`);
        current = await submitTurn(actorId, []);
        turns.push(current);
      }
      throw new Error(`wgpu-ui.render-budget-exhausted:${surfaceId}`);
    } finally {
      if (!delivered) {
        const kept = new Set(handoff.take());
        const restored = pairs.filter(({ friendly }) => friendly === null || kept.has(friendly)).map(({ wire }) => wire);
        if (!handoff.retired() && restored.length) pendingTurnEffects.set(instanceId, [...restored, ...(pendingTurnEffects.get(instanceId) ?? [])]);
      }
      phase.leave();
      if (spawnedJobs) drainTypedOperations(instanceId);
    }
  };
  return { renderSurface };
}

/** 🚦️ Builds the outcome broadcast, the spawned job drain, the typed operation drain and the queued turn driver. */
export function createTurnDrivers({ requireUiRoute, executeFor, state, closingInstances, actorIdByInstance, requireActorId, pluginId, requestRuntimeWake = () => {} }: Pick<ReturnType<typeof createInstanceBookkeeping>, "requireUiRoute" | "executeFor" | "state" | "closingInstances" | "actorIdByInstance" | "requireActorId"> & { readonly pluginId: string; readonly requestRuntimeWake?: () => void }) {
  /** 📤️📥️ Backs `channelHandle.enqueue`/`.outcomes` below — one broadcast per `loadPluginModule` call,
   * matching the handle's own lifetime: every instance this call's `createApp` ever opens shares it,
   * and each instance's `AppChannelClient` filters to its own `instanceId` (`pumpOutcomes`'s own doc in
   * `💻️os/🟦️.ts`). Mirrors `PluginRuntime`'s own `turnOutcomes`/`loadPluginModule` exactly. */
  const turnOutcomes = createTurnOutcomeBroadcast<TurnOutcome>();
  const isolatedJobs = new Set<string>();
  const deliverSpawnedTurn = async (instanceId: number, actorId: string, job: bigint, event: Parameters<typeof submitTurn>[1][number], background = false, activation?: ShardActorActivationLease, initial?: WireTurnResult): Promise<WgpuSpawnedJobDrain> => {
    const drive = new WgpuTypedOperationDrive(instanceId);
    const route = requireUiRoute(instanceId);
    const turnActivation = activation ?? route.lifecycle.activation;
    const before = route.bodyRevision ?? 0;
    const execute = executeFor(actorId);
    const settled = [initial ?? await submitTurn(actorId, [event], undefined, activation)];
    settled.push(...await route.accept(settled[0]!, execute));
    await drive.observe(settled);
    for (let settle = 0; drive.owesASettle(settled.at(-1)) && settle < WGPU_TYPED_OPERATION_SETTLE_LIMIT; settle += 1) {
      const next = await submitTurn(actorId, drive.takeAcknowledgements(), undefined, activation);
      const more = [next, ...await route.accept(next, execute)];
      settled.push(...more); await drive.observe(more);
      if (!drive.progressed(more)) break;
      await yieldWgpuUi();
    }
    if (background && !currentActivation(instanceId, actorId, turnActivation)) return { frames: [], last: settled.at(-1) };
    const hostEffects = drive.hostEffects(settled), frames: Uint8Array[] = [];
    for (const effect of hostEffects) { const frame = shellFrameBytes(effect, instanceId); if (frame && shellFrameAnswersACaller(frame)) frames.push(frame); }
    const beforeEffects = pendingTurnEffects.get(instanceId)?.length ?? 0;
    stashLeftoverHostEffects(instanceId, hostEffects);
    const liveBackground = background && currentActivation(instanceId, actorId, turnActivation);
    const completed = hostEffects.some(effect => {
      const frame = shellFrameBytes(effect, instanceId);
      if (!frame) return false;
      try { return "OperationCompleted" in decodeAppFrame(frame); } catch { return true; }
    });
    if (liveBackground && !completed) {
      const pending = pendingTurnEffects.get(instanceId) ?? [];
      const fresh = pending.slice(beforeEffects);
      const requestedEffects = fresh.map(effect => effect.tag === "dispatch-action" && !shellFrameBytes(effect, instanceId) ? wgpuHostEffect(effect) : null);
      if (beforeEffects === 0 && requestedEffects.length > 0 && requestedEffects.every((effect): effect is Effect => effect !== null)) {
        stashOperationPublication(instanceId, { completed: false, requestedEffects });
        pendingTurnEffects.delete(instanceId);
        requestRuntimeWake();
      }
    }
    publishBackgroundRevisionV1(instanceId, before, route.bodyRevision ?? 0, liveBackground, stashOperationPublication, requestRuntimeWake);
    drive.report(`job=${job}`);
    return { frames, last: settled.at(-1) };
  };
  /** 🧵️ Runs every job this instance's guest asked for, and answers each one with the
   * `Event::JobCompleted` it is waiting on — the wgpu half of the shared `driveSpawnedJob` contract
   * (`🖼️wire-turn/🟦️.ts`, rule owned by `kernel::spawnedJobCompletion`).
   *
   * MUST be called from inside a {@link serializeWgpuActorCall} body: it submits turns on `actorId`,
   * so running it outside the actor's own chain would interleave with a command's continuations.
   *
   * A drive that refuses still answers — with the refusal bytes as a `fault` — because the guest has a
   * parked future on this job id and a host that says nothing leaves the interaction hanging forever,
   * which is the shape the dropped effect already had. */
  const drainSpawnedJobs = async (instanceId: number, actorId: string): Promise<WgpuSpawnedJobDrain> => {
    const frames: Uint8Array[] = [];
    let last: WireTurnResult | undefined;
    const client = getShardClient();
    const portFor = (activation: ShardActorActivationLease): SpawnedJobPort => ({
      startJob: (job, kind, input) => client.startJob(activation, job, kind, input),
      stepJob: (job, budget) => client.stepJob(activation, job, budget),
      cancelJob: async (job) => { await client.cancelJob(activation, job); },
    });
    for (let round = 0; round < WGPU_SPAWNED_JOB_ROUNDS; round += 1) {
      const jobs = takeSpawnedJobs(instanceId);
      if (jobs.length === 0) return { frames, last };
      for (const job of jobs) {
        if (job.placement === "isolated" && job.kind !== FRAMEWORK_RESERVED_JOB_KIND) {
          const key = `${actorId}#${job.job}`;
          if (isolatedJobs.has(key)) continue;
          isolatedJobs.add(key);
          let cancelled = false;
          const jobActivation = requireUiRoute(instanceId).lifecycle.activation;
          const unregister = registerIsolatedJobCancellation(instanceId, job.job, () => { cancelled = true; });
          const live = () => !cancelled && currentActivation(instanceId, actorId, jobActivation);
          void runIsolatedSpawnedJob({ job: job.job, kind: job.kind, input: job.input, port: portFor(jobActivation), live, serialize: (work) => serializeWgpuActorCall(actorId, work), yieldTurn: yieldWgpuUi, onAdmission: async () => {
            const delivered = await serializeWgpuActorCall(actorId, async () => live() ? deliverSpawnedTurn(instanceId, actorId, job.job, { kind: "job-progress", payload: { job: job.job, progress: [] } }, true) : undefined);
            if (!delivered || !live()) return;
            if (delivered.frames.length) turnOutcomes.push({ instanceId, frames: delivered.frames });
            void drainTypedOperations(instanceId);
          } }).catch((error) => ({ steps: 0, outcome: { fault: new TextEncoder().encode(error instanceof Error ? error.message : String(error)) } })).then(async (completion) => {
            if (!live()) return;
            const delivered = await serializeWgpuActorCall(actorId, async () => live() ? deliverSpawnedTurn(instanceId, actorId, job.job, spawnedJobCompletedEvent(job.job, completion), true) : undefined);
            if (!delivered || !live()) return;
            if (delivered.frames.length) turnOutcomes.push({ instanceId, frames: delivered.frames });
            void drainTypedOperations(instanceId);
          }).catch((error) => { if (live()) turnOutcomes.push({ instanceId, error }); }).finally(() => { unregister(); isolatedJobs.delete(key); });
          continue;
        }
        const started = performance.now();
        const jobActivation = requireUiRoute(instanceId).lifecycle.activation;
        let completion: SpawnedJobCompletion;
        try {
          completion = await driveSpawnedJob({
            job: job.job, kind: job.kind, input: job.input, port: portFor(jobActivation),
            continueAfterAdmission: job.kind === FRAMEWORK_RESERVED_JOB_KIND ? async () => {
              await yieldWgpuUi();
              if (!currentActivation(instanceId, actorId, jobActivation)) throw new Error("wgpu-job.owner-retired");
            } : undefined,
          });
        } catch (error) {
          const detail = error instanceof Error ? error.message : String(error);
          completion = { steps: 0, outcome: { fault: new TextEncoder().encode(detail) } };
        }
        const delivered = await deliverSpawnedTurn(instanceId, actorId, job.job, spawnedJobCompletedEvent(job.job, completion));
        frames.push(...delivered.frames);
        last = delivered.last ?? last;
      }
    }
    forgetSpawnedJobs(instanceId);
    return { frames, last };
  };
  /** 🔁️ Keeps an instance's mounted typed operations advancing once no host call is left to drive
   * them — the wgpu twin of `PluginRuntime`'s own `drainTypedOperations`, on the SAME shared
   * {@link drainTypedOperationBatches} loop. A `flowEvalTick` is a `Migrated` interactive job: it
   * returns its "started" reply on the first turn and then needs hundreds more reactor turns to reach
   * its terminal page, so without this poll the actor simply stops and `flowEvalResolve` never
   * arrives. Frames a poll uncovers are published on this instance's own outcome stream, where
   * `AppChannelClient`'s pump routes them exactly as a command reply's. */
  const currentActivation = (instanceId: number, actorId: string, activation: ShardActorActivationLease): boolean => {
    if (!wgpuNaturalBackgroundLiveV1(actorIdByInstance.get(instanceId) === actorId, state.disposing, closingInstances.has(instanceId), naturalLanes.retiring(instanceId))) return false;
    try {
      activation.assertActive();
      return requireUiRoute(instanceId).lifecycle.activation === activation;
    } catch { return false; }
  };
  const absorbHostEffects = (instanceId: number, effects: readonly WireVariant[]): Uint8Array[] => {
    const frames: Uint8Array[] = [];
    const leftover = pendingTurnEffects.get(instanceId) ?? [];
    let queued = false;
    for (const effect of effects) {
      if (effect.tag === "set-timer") continue;
      if (effect.tag === "load-operation-document") { queued = queueHostDocumentEffect(instanceId, effect) || queued; continue; }
      if (offerWgpuLinkedRead(instanceId, effect) || admitSpawnedJob(instanceId, effect)) continue;
      const frame = shellFrameBytes(effect, instanceId);
      if (frame && shellFrameAnswersACaller(frame)) frames.push(frame);
      else if (!frame || !stashOperationProgress(instanceId, frame)) leftover.push(effect);
    }
    if (leftover.length > WGPU_TYPED_OPERATION_EFFECT_CAPACITY) throw new Error(`wgpu-bridge typed-operation host effects for instance ${instanceId} exceeded their ${WGPU_TYPED_OPERATION_EFFECT_CAPACITY}-entry authority`);
    pendingTurnEffects.set(instanceId, leftover);
    if (queued) requestRuntimeWake();
    return frames;
  };
  const drainingInstances = new Set<number>();
  const pendingWakes = new Set<number>();
  const pendingAcknowledgements = new Map<number, TypedOperationAckEvent[]>();
  const drainTypedOperations = async (instanceId: number, acknowledgements: readonly TypedOperationAckEvent[] = []): Promise<void> => {
    const drainActorId = actorIdByInstance.get(instanceId);
    const live = (): boolean => drainActorId !== undefined && wgpuNaturalBackgroundLiveV1(actorIdByInstance.get(instanceId) === drainActorId, state.disposing, closingInstances.has(instanceId), naturalLanes.retiring(instanceId));
    if (!live()) return;
    if (acknowledgements.length) pendingAcknowledgements.set(instanceId, [...(pendingAcknowledgements.get(instanceId) ?? []), ...acknowledgements]);
    if (drainingInstances.has(instanceId)) { pendingWakes.add(instanceId); return; }
    drainingInstances.add(instanceId);
    const drive = new WgpuTypedOperationDrive(instanceId);
    let drainActivation: ShardActorActivationLease | undefined;
    try {
      const activation = requireUiRoute(instanceId).lifecycle.activation;
      drainActivation = activation;
      const outcome = await drainTypedOperationBatches(
        WGPU_TYPED_OPERATION_DRAIN_BUDGET,
        live,
        async () => serializeWgpuActorCall(drainActorId!, async () => {
          const actorId = drainActorId!;
          if (!currentActivation(instanceId, actorId, activation)) throw new Error("wgpu-job.owner-retired");
          const route = requireUiRoute(instanceId);
          const execute = executeFor(actorId);
          const owed = [...(pendingAcknowledgements.get(instanceId) ?? []), ...drive.takeAcknowledgements()];
          pendingAcknowledgements.delete(instanceId);
          const before = route.bodyRevision;
          const turn = await submitTurn(actorId, owed, undefined, activation);
          const accepted = [turn, ...await route.accept(turn, execute)];
          publishBackgroundRevisionV1(instanceId, before, route.bodyRevision, live() && actorIdByInstance.get(instanceId) === actorId, stashOperationPublication, requestRuntimeWake);
          await drive.observe(accepted);
          const frames = absorbHostEffects(instanceId, drive.hostEffects(accepted));
          const jobDrain = await drainSpawnedJobs(instanceId, actorId);
          frames.push(...jobDrain.frames);
          if (frames.length > 0) turnOutcomes.push({ instanceId, frames });
          const latest = jobDrain.last ?? accepted.at(-1);
          return { status: drive.owesASettle(latest) || pendingAcknowledgements.has(instanceId) ? "more-work" : latest?.status, nextWake: latest?.nextWake ?? null };
        }),
        yieldWgpuUi,
      );
      const owed = drive.takeAcknowledgements();
      if (owed.length) pendingAcknowledgements.set(instanceId, [...(pendingAcknowledgements.get(instanceId) ?? []), ...owed]);
      drive.report(`drain polls=${outcome.polls} stopped=${outcome.stopped}`);
    } catch (error) {
      console.error(`wgpu-bridge typed-operation drain failed for instance ${instanceId}`, error);
      turnOutcomes.push({ instanceId, error });
      if (drainActorId !== undefined && drainActivation && currentActivation(instanceId, drainActorId, drainActivation)) {
        stashOperationPublication(instanceId, { completed: false, fault: error instanceof Error ? error.message : String(error) });
        requestRuntimeWake();
      }
    } finally {
      drainingInstances.delete(instanceId);
      const wake = pendingWakes.delete(instanceId);
      if ((wake || pendingAcknowledgements.has(instanceId)) && live()) void drainTypedOperations(instanceId);
      else if (!live()) pendingAcknowledgements.delete(instanceId);
    }
  };
  type HostDocumentOwner = { readonly activation: ShardActorActivationLease; readonly ledger: HostEffectLedger; readonly queue: WgpuAttributedDocumentEffect[]; readonly progress: Map<string, { readonly completed: bigint; readonly bytes: Uint8Array; sent: boolean }>; flushing: boolean };
  const hostOwners = new Map<number, HostDocumentOwner>();
  const hostOwner = (instanceId: number): HostDocumentOwner => {
    let owner = hostOwners.get(instanceId);
    if (owner === undefined) { owner = { activation: requireUiRoute(instanceId).lifecycle.activation, ledger: new HostEffectLedger(), queue: [], progress: new Map(), flushing: false }; hostOwners.set(instanceId, owner); }
    return owner;
  };
  const originToken = (instanceId: number, origin: WgpuAttributedDocumentEffect["origin"]): HostEffectToken => ({ receiver: instanceId, operation: BigInt(origin.operation), generation: BigInt(origin.generation), sequence: origin.sequence, attempt: origin.attempt });
  /** 🪪️ Takes custody of one attributed document effect, so its outcome and progress are owned by its exact identity. */
  const adoptHostDocumentEffect = (instanceId: number, operation: bigint, generation: bigint, sequence: number, attempt: number): void => hostOwner(instanceId).ledger.adopt(hostEffectKey({ receiver: instanceId, operation, generation, sequence, attempt }));
  const queueHostDocumentEffect = (instanceId: number, effect: WireVariant): boolean => {
    const attributed = wgpuAttributedDocumentEffectV1(effect, instanceId), owner = hostOwner(instanceId);
    if (!owner.ledger.claim(hostEffectKey(originToken(instanceId, attributed.origin)))) return false;
    owner.queue.push(attributed);
    return true;
  };
  /** 📦️ Hands out one queued attributed document effect, waking the runtime again while more wait; refused once its activation retired. */
  const takeAttributedDocumentEffect = (instanceId: number): WgpuAttributedDocumentEffect | null => {
    const owner = hostOwners.get(instanceId);
    if (owner === undefined) return null;
    owner.activation.assertActive();
    const effect = owner.queue.shift() ?? null;
    if (owner.queue.length > 0) requestRuntimeWake();
    return effect;
  };
  /** 🧹️ Releases every adopted effect of one instance and aborts what is still running. */
  const retireHostDocumentEffects = (instanceId: number): void => {
    const owner = hostOwners.get(instanceId);
    if (owner === undefined) return;
    hostOwners.delete(instanceId);
    owner.queue.length = 0;
    owner.progress.clear();
    owner.ledger.retire();
  };
  const hostMessage = (instanceId: number, bytes: Uint8Array) => ({ kind: "message" as const, payload: { source: { tag: "shell" as const, val: instanceId }, payload: Array.from(bytes) } });
  const submitHostTurn = async (instanceId: number, actorId: string, owner: HostDocumentOwner, events: Parameters<typeof submitTurn>[1]): Promise<WireTurnResult[]> => {
    owner.activation.assertActive();
    const route = requireUiRoute(instanceId), turn = await submitTurn(actorId, events, undefined, owner.activation);
    return [turn, ...await route.accept(turn, executeFor(actorId))];
  };
  const settleHostTurns = async (instanceId: number, turns: readonly WireTurnResult[]): Promise<void> => {
    const drive = new WgpuTypedOperationDrive(instanceId);
    await drive.observe(turns);
    const frames = absorbHostEffects(instanceId, drive.hostEffects(turns));
    if (frames.length > 0) turnOutcomes.push({ instanceId, frames });
    if (drive.owesASettle(turns.at(-1))) void drainTypedOperations(instanceId, drive.takeAcknowledgements());
  };
  const naturalLanes = createWgpuNaturalLaneOwnerV1({
    capture: (instance: number) => {
      const actorId = requireActorId(instance), route = requireUiRoute(instance), activation = route.lifecycle.activation;
      if (!Number.isSafeInteger(state.eventSeq + 1)) throw new Error("natural-source.sequence");
      const seq = BigInt(++state.eventSeq);
      return { instance, actorId, route, activation, seq, assertCurrent: () => {
        if (actorIdByInstance.get(instance) !== actorId || requireUiRoute(instance) !== route) throw new Error("natural-source.owner-retired");
        activation.assertActive();
      } };
    },
    serialize: (actor, work) => serializeWgpuCommandIngressV1(actor, work),
    lane: scope => createWgpuNaturalLaneV1(scope, {
      actor: work => serializeWgpuActorCall(scope.actorId, work),
      submit: (events, page) => submitTurn(scope.actorId, events, page, scope.activation),
      accept: turn => scope.route.accept(turn, executeFor(scope.actorId)),
      drive: new WgpuTypedOperationDrive(scope.instance),
      publish: effects => {
        const frames = absorbHostEffects(scope.instance, effects);
        if (frames.length) turnOutcomes.push({ instanceId: scope.instance, frames });
      },
      drain: () => { void drainTypedOperations(scope.instance); },
      limit: WGPU_TYPED_OPERATION_SETTLE_LIMIT,
    }),
  });
  /** 🤝️ Delivers one host outcome to its guest and settles it only once the guest's exact receipt page is acknowledged; a mismatching page stays unacknowledged and the outcome stays owned for retry. */
  const acknowledgeHostDocumentOutcome = async (instanceId: number, bytes: Uint8Array): Promise<boolean> => {
    const receipt = decodeHostReceipt(bytes);
    if (receipt === null || receipt.receiver !== instanceId) throw new Error("host-receipt.invalid");
    const owner = hostOwner(instanceId), key = hostEffectKey(receipt);
    owner.activation.assertActive();
    if (!owner.ledger.has(key)) throw new Error("host-receipt.unowned");
    if (owner.ledger.settled(key)) return true;
    const actorId = requireActorId(instanceId);
    const answer = await serializeWgpuActorCall(actorId, async () => {
      const delivered = await submitHostTurn(instanceId, actorId, owner, [hostMessage(instanceId, bytes)]);
      const pages = delivered.flatMap(turn => turn.effects.flatMap(effect => { const page = typedOperationResult(effect); return page?.lane === TYPED_OPERATION_LANE_HOST_CANCEL && hostReceiptMatchesV1(bytes, page.payload) ? [page] : []; }));
      if (pages.length === 0) return { matched: false, turns: delivered };
      return { matched: true, turns: [...delivered, ...await submitHostTurn(instanceId, actorId, owner, pages.map(page => page.acknowledgement))] };
    });
    await settleHostTurns(instanceId, answer.turns);
    if (answer.matched) { owner.ledger.settle(key); owner.progress.delete(key); }
    return answer.matched;
  };
  const nextUnsentProgress = (owner: HostDocumentOwner) => [...owner.progress.values()].find(entry => !entry.sent);
  const flushHostProgress = async (instanceId: number, owner: HostDocumentOwner): Promise<void> => {
    try {
      for (let next = nextUnsentProgress(owner); next !== undefined; next = nextUnsentProgress(owner)) {
        next.sent = true;
        const actorId = requireActorId(instanceId), bytes = next.bytes;
        await settleHostTurns(instanceId, await serializeWgpuActorCall(actorId, () => submitHostTurn(instanceId, actorId, owner, [hostMessage(instanceId, bytes)])));
      }
    } catch { owner.progress.clear(); }
    finally { owner.flushing = false; }
  };
  /** 📈️ Reports absolute host load progress of one adopted effect; only the newest value waits while the actor is busy, and a value below one already reported is dropped. */
  const notifyHostDocumentProgress = (instanceId: number, bytes: Uint8Array): void => {
    const decoded = decodeHostProgress(bytes), owner = hostOwners.get(instanceId);
    if (decoded === null || owner === undefined || decoded.token.receiver !== instanceId) return;
    const key = hostEffectKey(decoded.token);
    if (!owner.ledger.has(key) || owner.ledger.settled(key) || (owner.progress.get(key)?.completed ?? 0n) > decoded.completed) return;
    owner.progress.set(key, { completed: decoded.completed, bytes, sent: false });
    if (owner.flushing) return;
    owner.flushing = true;
    void flushHostProgress(instanceId, owner);
  };
  const deliverTimer = async (instanceId: number, actorId: string, activation: ShardActorActivationLease, id: bigint): Promise<void> => {
    const live = () => currentActivation(instanceId, actorId, activation);
    if (!live()) return;
    const delivered = await serializeWgpuActorCall(actorId, async () => {
      if (!live()) return undefined;
      const route = requireUiRoute(instanceId);
      const initial = coerceTurnResult(await executeFor(actorId)(() => route.lifecycle.pollTimer(id, DEFAULT_SHARD_BUDGET)));
      return deliverSpawnedTurn(instanceId, actorId, id, { kind: "timer", payload: { id } }, true, activation, initial);
    });
    if (!delivered || !live()) return;
    if (delivered.frames.length) turnOutcomes.push({ instanceId, frames: delivered.frames });
    requestRuntimeWake();
    void drainTypedOperations(instanceId);
  };
  const runQueuedTurnSerialized = async (instanceId: number, actorId: string, events: readonly Uint8Array[]): Promise<void> => {
    try {
      requireActorId(instanceId);
      const route = requireUiRoute(instanceId);
      const activation = route.lifecycle.activation;
      const execute = executeFor(actorId);
      const results: WireTurnResult[] = [];
      const drive = new WgpuTypedOperationDrive(instanceId);
      const accept = async (turn: WireTurnResult): Promise<void> => {
        const accepted = [turn, ...await route.accept(turn, execute)];
        results.push(...accepted);
        await drive.observe(accepted);
      };
      for (let commandIndex = 0; commandIndex < events.length; commandIndex += 1) {
        state.eventSeq += 1;
        const pages = createShardCommandIngressPages({
          owner: BigInt(instanceId),
          generation: 1n,
          commandIndex,
          commandCount: events.length,
          instance: instanceId,
          seq: BigInt(state.eventSeq),
          command: events[commandIndex]!,
        });
        let terminal: string | undefined;
        for (let pageIndex = 0, offers = 0; pageIndex < pages.length;) {
          const submitted = await submitTurn(actorId, drive.takeAcknowledgements(), pages[pageIndex]!, activation);
          await accept(submitted);
          terminal = submitted.commandIngress?.tag;
          if ((submitted.deferredEvents ?? 0) > 0 || terminal === "backpressure") {
            if ((offers += 1) > 1_024) throw new Error(`plugin ${pluginId}: command ingress plugin.command-page-stalled`);
            await new Promise<void>((resolve) => setTimeout(resolve, 0));
            continue;
          }
          if (terminal !== "page-accepted") break;
          pageIndex += 1;
        }
        for (let continuation = 0; terminal !== "command-complete" && continuation < 1_024; continuation += 1) {
          if (terminal === "fault") throw new Error(`plugin ${pluginId}: command ingress fault`);
          // 🚦️ backpressure is the guest asking for another turn (its slice ended or its single ingress owner is still assembling); the owner is retained, so keep draining within the ceiling instead of failing the command.
          await new Promise<void>((resolve) => setTimeout(resolve, 25));
          const continued = await submitTurn(actorId, drive.takeAcknowledgements(), undefined, activation);
          await accept(continued);
          terminal = continued.commandIngress?.tag;
        }
        if (terminal !== "command-complete") throw new Error(`plugin ${pluginId}: command ingress did not complete within 1024 continuations`);
      }
      for (let settle = 0; drive.owesASettle(results.at(-1)) && settle < WGPU_TYPED_OPERATION_SETTLE_LIMIT; settle += 1) {
        const before = results.length;
        await accept(await submitTurn(actorId, drive.takeAcknowledgements(), undefined, activation));
        if (!drive.progressed(results.slice(before))) break;
        await yieldWgpuUi();
      }
      const outFrames: Uint8Array[] = [];
      for (const effect of drive.hostEffects(results)) {
        const frame = shellFrameBytes(effect, instanceId);
        if (frame && shellFrameAnswersACaller(frame)) outFrames.push(frame);
      }
      stashLeftoverHostEffects(instanceId, drive.hostEffects(results));
      const jobDrain = await drainSpawnedJobs(instanceId, actorId);
      outFrames.push(...jobDrain.frames);
      const leftover = pendingTurnEffects.get(instanceId) ?? [];
      const leftoverFriendly = leftover.map((effect) => wgpuHostEffect(effect)).filter((effect): effect is Effect => effect !== null);
      drive.report("command");
      turnOutcomes.push({ instanceId, frames: outFrames });
      if (drive.owesASettle(jobDrain.last ?? results.at(-1))) void drainTypedOperations(instanceId, drive.takeAcknowledgements());
    } catch (error) {
      turnOutcomes.push({ instanceId, error });
    }
  };
  /** 🔀️ Frames every `AppCommand`/`AppFrame` `AppChannelClient` sends through — one `"app-command"`
   * shard event per batched frame, demuxing the resulting turn's `Effect::SendMessage{Shell}` replies
   * back into frames and stashing everything else as this instance's leftover effects
   * (`performInvocation` drains them) — pushed onto {@link turnOutcomes} instead of returned, since
   * `PluginWasmHandle.enqueue` is fire-and-forget (channel v12/H1-react retired the old synchronous
   * `exchange(instanceId, frames) -> Promise<frames>` RPC shape this file was first ported against). A
   * turn-submission failure becomes an `error`-shaped outcome rather than an uncaught rejection, since
   * nothing here awaits this function's own promise. Mirrors `PluginRuntime`'s own `runQueuedTurn`. */
  const runQueuedTurn = async (instanceId: number, events: readonly Uint8Array[], dispatch?: PluginDispatchHintV1): Promise<void> => {
    try {
      const actorId = requireActorId(instanceId);
      await serializeWgpuCommandIngressV1(actorId, () => serializeWgpuActorCall(actorId, () => runQueuedTurnSerialized(instanceId, actorId, events), dispatch?.order), dispatch?.order);
    } catch (error) {
      turnOutcomes.push({ instanceId, error });
    }
  };
  const channelHandle: Pick<KernelPluginWasmHandle, "enqueue" | "outcomes"> = {
    enqueue: (instanceId, events, dispatch) => {
      void runQueuedTurn(instanceId, events, dispatch);
    },
    outcomes: turnOutcomes.stream,
  };
  return { drainSpawnedJobs, turnOutcomes, drainTypedOperations, channelHandle, deliverTimer, adoptHostDocumentEffect, takeAttributedDocumentEffect, acknowledgeHostDocumentOutcome, notifyHostDocumentProgress, retireHostDocumentEffects, naturalLanes };
}
