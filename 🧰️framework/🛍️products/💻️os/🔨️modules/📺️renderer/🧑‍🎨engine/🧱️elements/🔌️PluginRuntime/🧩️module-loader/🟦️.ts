import { abortExtensionRequestsForActor } from "../../🛠️ShellHelpers/🛑️extension-io/🟦️.ts";
/** 🧩️ `loadPluginModule` and the phases that assemble the handle: descriptor resolution, the kernel handle and the refresh, extension-completion, inbound-invoke and document-port surfaces.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | PluginRuntime}, which re-exports every public name below so import specifiers stay unchanged.
 */

import { answerGuestBlob, guestBlobStore, type GuestBlobEffect } from "../🛰️runtime-singletons/guest-blob-effect.ts";
import { createLinkedReadServer } from "../🛰️runtime-singletons/linked-read-effect.ts";
import { extensionSession, hostExtensionSessions } from "../../../../../../../../🔨️modules/🎠️kernel/🔀️extension-routing/🟦️.ts";
import { publishedModuleUrl } from "@semio-tech/framework/assets/published-page";
// #region 🔌️Adapters
import {
  type InvocationResponse,
  resolveWindowActions,
  type PluginUiRefreshRequest,
  type PluginUiRefreshResponse,
  SemioFaultError,
  GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES,
  GUEST_HOST_ANSWER_CEILING_BYTES,
  guestAnswerPages
} from "@semio-tech/framework";
// #endregion 🔌️Adapters
import {
  decodePackValue,
  encodePackValue
} from "@semio-tech/framework/packs";
import {
  decodeAppFrame,
  decodeConflictsFromWire,
  decodeFaultFromWire,
  decodeMergeReportFromWire,
  faultDisplayMessage
} from "@semio-tech/framework/app-channel";
import { DOCUMENT_BACKBONE_RETENTION_LIMITS } from "@semio-tech/framework/replication";
import { DEFAULT_UI_DOCUMENT_LIMITS } from "../../📃️UiDocumentStore/🟦️.tsx";
import { activationReasonForAppId, type AppDefinition } from "@semio-tech/framework";
import { descriptorPackageAssets, descriptorPackageComponents, descriptorPackageMemory, fetchDescriptorManifest } from "@semio-tech/framework";
import { type PluginWasmHandle as KernelPluginWasmHandle } from "@semio-tech/framework";
import { settleFailedInstanceOpen } from "@semio-tech/framework/actor/shard-client/heartbeat";
import { type ShardEventEnvelope } from "@semio-tech/framework/actor/shard-client/wire";
import { OwnedUiInstance } from "@semio-tech/ui-contract/retained/instance";
import { hopTrace } from "@semio-tech/framework-trace";
import { shardTurnCarriesNothingV1 } from "@semio-tech/framework-actor/wire-turn/more-work-drive";
import { hostContinuations } from "@semio-tech/framework/async/continuation";
import { continueOpeningWithTimers } from "../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/⏱️timers/🟦️.ts";
import { guestMemoryQuotasV1 } from "../../../../../../../../🔨️modules/⏱️trace/🧮️memory/🎚️grant/🟦️.ts";
import { createMountedActorTimerOwner } from "../🧵️turn-dispatch/actor-timers.ts";
import { createRequestActorTimerOwner } from "../🧵️turn-dispatch/request-timers.ts";
import { yieldPluginUiContinuation } from "../⏩️continuation-yield/🟦️.ts";
import { commandStallWatch } from "../🧵️turn-dispatch/🟦️.ts";
import { createNaturalSourceRuntimeV1 } from "../📚️natural-source/🚪️runtime/🟦️.ts";
import type { ShardInstanceOpenPurpose, ShardNaturalSourceDeclaration } from "@semio-tech/framework/actor/shard-client/wire";
import { driveInboundRequest, wireTurnStatusTag } from "@semio-tech/framework/actor/wire-turn";
import { BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES } from "@semio-tech/framework/wire-contracts";
import {
  ActorDocumentBindingV1,
  type ActorDocumentMessagePortV1,
  bindActorDocumentV1,
  encodeDocumentBackboneControlV1,
  releaseActorDocumentBindingV1,
  splitDocumentBackboneControlTurnV1
} from "@semio-tech/framework/backbone/binding";
import { notePluginLoadProgress, notePluginLoadProgressForInFlightV1, sharedDescriptorManifestV1, withPluginLoadInFlightV1 } from "../🫀️load-progress/🟦️.ts";
import { type PluginDocumentBindingV1, type PluginExtensionCompletion, type PluginExtensionInvokeContext, type PluginWasmHandle } from "../🧷️handle-contract/🟦️.ts";
import { coerceTurnResult, documentPortHotBytes, retainedSurfaceId, shellFrameBytes, wirePatchSurfaceId, type WireVariant } from "../🪝️wire-codec/🟦️.ts";
import { withTypedOperationCall } from "../📬️typed-result/🟦️.ts";
import { getActivationRegistry, rememberInstanceForRecovery, registerOpeningLoss } from "../🛰️runtime-singletons/🟦️.ts";
import { serializeCommandIngressForActor, serializeUiRefreshForActor, submitPluginLifecycleTurn } from "../🧵️turn-dispatch/🟦️.ts";
import { PluginUiIntakeRejectedError } from "../🧺️handle-ui-intake/rejection.ts";
import { SurfaceRenderRefusedError, effectsRequestOperationProgressV1, PLUGIN_UI_CONTINUATION_LIMIT, settlePluginTurn } from "../🔁️turn-settle/🟦️.ts";
import { uiRefreshSurfaceEvents, pluginSurfaceRef } from "../🖼️surface-refresh/🟦️.ts";
import { invocationFromFrames, noteGuestIngressV1 } from "../📥️invocation-frames/🟦️.ts";
import { adaptPluginHandle, currentPluginRuntimeActor, pluginRuntimeActorSettled } from "../🔗️channel-adapter/🟦️.ts";
import {
  createInstanceTable,
  createPluginHandleScope,
  createRequestActor,
  type PluginHandleScope,
  takeNextGlobalInstanceId
} from "../🪢️handle-scope/🟦️.ts";
import { createRetainedUiIntake } from "../🧺️handle-ui-intake/🟦️.ts";
import { createSpawnedJobDriver, createTurnPump } from "../🚚️handle-turn-drive/🟦️.ts";
import { createPluginActivity } from "./activity.ts";
import { captureManifestPublicationBatchV1, createManifestPublication, type ManifestPublicationBatchV1, type ManifestPublicationV1 } from "./manifest-publication.ts";
import { createClosedPluginInstances, createDetachedPluginRetirements, PluginHandleRetirementError } from "../🪢️handle-scope/detached-retirement.ts";

const detachedPluginRetirements = createDetachedPluginRetirements(undefined, error => console.error("React detached plugin retirement failed", error));

//#region 🔖️plugin-runtime
/** 🚦️ Resolves the small descriptor request before starting the shard-worker module graph, keeping
 * cold browser connection capacity available for the request that lets plugin loading complete. */
export async function resolveDescriptorBeforeRuntime<TManifest, TRuntime>(loadDescriptor: () => Promise<TManifest>, initializeRuntime: () => TRuntime): Promise<{ readonly manifest: TManifest; readonly runtime: TRuntime }> {
  const manifest = await loadDescriptor();
  return { manifest, runtime: initializeRuntime() };
}

/** 🚦️ Phase 1 of {@link loadPluginModule}: resolves the descriptor and prepares an activation entry. Returns the in-flight load promise itself (never an `async` wrapper around it), so
 * the caller's `await` costs exactly the microtask hops the inline form did. */
function resolvePluginDescriptorAndEntry(pluginId: string, moduleUrl: string, signal: AbortSignal | undefined, manifestPluginId: string) {
  moduleUrl = publishedModuleUrl(moduleUrl);
  return withPluginLoadInFlightV1(pluginId, async () => {
    const resolved = await resolveDescriptorBeforeRuntime(
      () => sharedDescriptorManifestV1(pluginId, moduleUrl, () => fetchDescriptorManifest(manifestPluginId, moduleUrl, signal, () => {notePluginLoadProgressForInFlightV1();})),
      getActivationRegistry,
    );
    notePluginLoadProgress(pluginId);
    const assets = descriptorPackageAssets(resolved.manifest);
    const components = descriptorPackageComponents(resolved.manifest);
    const memory = descriptorPackageMemory(resolved.manifest);
    const entry = { pluginId, moduleUrl, caps: [], ...(manifestPluginId === pluginId ? {} : { manifestPluginId }), ...(assets.length === 0 ? {} : { assets }), ...(components === undefined ? {} : { components }), ...(memory === undefined ? {} : { memory }) };
    notePluginLoadProgress(pluginId);
    return { ...resolved, entry };
  });
}

/** 🧬️ Phase 8 of {@link loadPluginModule}: the kernel `PluginWasmHandle` this module constructs — instance creation,
 * retirement, the `enqueue`/`outcomes` turn ABI and disposal. */
function createKernelHandle(scope: PluginHandleScope, instances: ReturnType<typeof createInstanceTable>, ui: ReturnType<typeof createRetainedUiIntake>, requestActors: ReturnType<typeof createRequestActor>, turns: ReturnType<typeof createTurnPump>, jobs: ReturnType<typeof createSpawnedJobDriver>, mediaImportSignals: ReadonlyMap<number, AbortSignal>, isPublished: () => boolean, settled: () => void) {
  const { pluginId, manifest, registry, shardClient, turnOutcomes, state, actorIdByInstance, appIdByInstance, closingInstances, openingInstances, retiringInstances, documentBindings, lifecycleByInstance, uiOwnerByInstance, uiSurfaceByInstance, uiIntakesByInstance, uiReadsByInstance } = scope;
  const { requireActorId, releaseInstanceMaps } = instances;
  const { acceptUiPatches, retireInstanceLifecycle } = ui;
  const { retireRequestActor } = requestActors;
  const { runQueuedTurn } = turns;
  const closedInstances = createClosedPluginInstances();
  const actorTimers = new Map<number, { actorId: string; dispose: () => void }>();
  const disposeActorTimers = (instanceId: number, actorId: string): void => { const owner = actorTimers.get(instanceId); if (owner?.actorId === actorId) { actorTimers.delete(instanceId); owner.dispose(); } };
  const openInstance = (appId: string, actor: Parameters<KernelPluginWasmHandle["createApp"]>[1], purpose: ShardInstanceOpenPurpose): Promise<number> => {
      if (state.disposing) return Promise.reject(new Error("plugin-handle.closed"));
      if (!isPublished()) return Promise.reject(new Error("plugin-handle.unpublished"));
      const instanceId = takeNextGlobalInstanceId();
      const actorId = `${pluginId}#${instanceId}`;
      actorIdByInstance.set(instanceId, actorId);
      appIdByInstance.set(instanceId,appId);
      const requireOpening = () => {
        if (state.disposing || closingInstances.has(instanceId) || actorIdByInstance.get(instanceId) !== actorId) throw new Error("plugin-handle.closed");
        if (!isPublished()) throw new Error("plugin-handle.unpublished");
      };
      const opening = Promise.resolve().then(async () => {
        requireOpening();
        await registry.activate(pluginId, actorId, activationReasonForAppId(appId), appId);
        requireOpening();
        state.eventSeq += 1;
        const lease = shardClient.captureInstanceLifecycle(actorId, instanceId);
        const activation = lease.activation;
        const unregisterCancellation = jobs.registerHostCancellation(instanceId, actorId);
        const live = () => { if (state.disposing || closingInstances.has(instanceId) || actorIdByInstance.get(instanceId) !== actorId) return false; try { activation.assertActive(); return true; } catch { return false; } };
        const timers = createMountedActorTimerOwner(actorId, hostContinuations, live, id => jobs.deliverTimer(instanceId, actorId, activation, id), error => turnOutcomes.push({ instanceId, error }));
        const unregisterOpeningLoss = registerOpeningLoss(actorId, () => disposeActorTimers(instanceId, actorId));
        actorTimers.set(instanceId, { actorId, dispose: () => { unregisterOpeningLoss(); unregisterCancellation(); timers.dispose(); } });
        lifecycleByInstance.set(instanceId, lease);
        registry.touch(actorId);
        const memoryBytes = registry.memoryGrantFor(pluginId);
        const opened = await submitPluginLifecycleTurn(
          lease,
          { kind: "open", input: { appId, purpose, actor: actor ?? (await pluginRuntimeActorSettled, currentPluginRuntimeActor), config: [], assets: [], capabilities: [], quotas: Array.from(encodePackValue(guestMemoryQuotasV1(memoryBytes))) } },
          "Interactive",
        );
        const openingTurns = [opened.turn];
        const remember = (turn: typeof opened.turn) => { openingTurns.push(turn); return turn; };
        await continueOpeningWithTimers(opened.turn, {
          opening: () => { requireOpening(); return lease.progress().kind === "opening" && !lease.pendingReceipt; },
          moreWork: turn => wireTurnStatusTag(turn.status) === "more-work",
          quiet: turn => shardTurnCarriesNothingV1({ ...turn.original, effects: turn.effects, ...(timers.pending() > 0 ? { nextWake: null } : {}) }),
          poll: async () => remember((await submitPluginLifecycleTurn(lease, { kind: "poll" }, "Interactive")).turn),
          pollTimer: async id => remember((await submitPluginLifecycleTurn(lease, { kind: "timer", id }, "Interactive")).turn),
          timersPending: () => timers.pending() > 0, take: timers.queue.take, next: timers.queue.next,
        });
        const captured = lease.pendingReceipt;
        const lifetime = lease.lifetime;
        if (!captured || captured.kind !== "captured" || !lifetime) throw new Error("plugin-ui.native-lifetime-required");
        const owner = new OwnedUiInstance(lease.activation, lifetime, DEFAULT_UI_DOCUMENT_LIMITS, { usizeBits: 32 });
        lease.bindHostRetirement(owner);
        uiOwnerByInstance.set(instanceId, owner);
        uiSurfaceByInstance.set(instanceId, new Map());
        uiIntakesByInstance.set(instanceId, new Set());
        rememberInstanceForRecovery({ pluginId, instanceId, actorId, release: () => { disposeActorTimers(instanceId, actorId); jobs.retireHostDocumentEffects(instanceId); scope.linkedReads.retire?.(instanceId); releaseInstanceMaps(instanceId, actorId); } });
        unregisterOpeningLoss();
        requireOpening();
        await withTypedOperationCall(actorId, `open#${instanceId}`, async (call) => {
          for (const turn of openingTurns) jobs.publishOpeningTurn(instanceId, await settlePluginTurn(actorId, turn, "Interactive", new Set(), next => acceptUiPatches(instanceId, next), false, activation, call), activation);
          requireOpening();
          const acknowledged = await submitPluginLifecycleTurn(lease, { kind: "receipt-ack", receipt: captured }, "Interactive");
          jobs.publishOpeningTurn(instanceId, await settlePluginTurn(actorId, acknowledged.turn, "Interactive", new Set(), turn => acceptUiPatches(instanceId, turn), false, activation, call), activation);
        });
        requireOpening();
        await timers.mount();
        return instanceId;
      });
      openingInstances.set(instanceId, opening);
      const forget = () => { if (openingInstances.get(instanceId) === opening) openingInstances.delete(instanceId); settled(); };
      return opening.then(value => { forget(); return value; }, error => {
        forget();
        return settleFailedInstanceOpen(error, () => handle.destroyApp(instanceId));
      });
  };
  const handle: KernelPluginWasmHandle & { readonly openNaturalSourceInstance: (appId: string, declaration: ShardNaturalSourceDeclaration, extent: number) => Promise<number> } = {
    manifest,
    createApp: (appId, actor) => openInstance(appId, actor, { tag: "ordinary" }),
    openNaturalSourceInstance: (appId, declaration, extent) => openInstance(appId, undefined, { tag: "natural-source", val: { declaration, extent } }),
    /** 🧹 Retires one instance. An instance whose `open` never bound a UI owner holds NO retained UI
     * — there is nothing to retire, only an actor to cancel — so a missing owner joins the missing
     * lifecycle branch instead of throwing. Throwing here is what turned a mid-boot
     * `shard 0 terminated` into `Framework OS boot failed: plugin-ui.native-owner-required`: the
     * failed-open cleanup above awaited this call, and its rejection replaced the real cause. */
    destroyApp: (instanceId) => {
      const previous = retiringInstances.get(instanceId);
      if (previous) return previous;
      const actorId = closedInstances.actorFor(instanceId) ?? actorIdByInstance.get(instanceId);
      if (!actorId) return Promise.resolve();
      closingInstances.add(instanceId);
      abortExtensionRequestsForActor(`${pluginId}:${instanceId}`, "requester retired");
      const retiring = Promise.resolve().then(() => closedInstances.release(instanceId, actorId, async () => {
        void hostExtensionSessions.close(extensionSession(pluginId, instanceId));
        commandStallWatch.retire(actorId);
        disposeActorTimers(instanceId, actorId);
        jobs.retireHostDocumentEffects(instanceId);
        scope.linkedReads.retire?.(instanceId);
        const opening = openingInstances.get(instanceId);
        const retirement = documentBindings.get(instanceId)?.port.retire();
        ui.beginOwnedUiSurfaceClose(instanceId);
        await Promise.all([opening?.then(() => {}, () => {}), retirement]);
        if (actorIdByInstance.get(instanceId) !== actorId) throw new Error("plugin-retirement.owner-changed");
        const lease = lifecycleByInstance.get(instanceId);
        const owner = uiOwnerByInstance.get(instanceId);
        if (!lease || !owner) return;
        await Promise.allSettled([...(uiReadsByInstance.get(instanceId) ?? [])]);
        await retireInstanceLifecycle(instanceId, lease, owner);
      }, () => {
        registry.cancel(actorId);
        releaseInstanceMaps(instanceId, actorId);
      }));
      retiringInstances.set(instanceId, retiring);
      const forget = () => { if (retiringInstances.get(instanceId) === retiring) retiringInstances.delete(instanceId); settled(); };
      void retiring.then(forget, forget);
      return retiring;
    },
    takeSegmentedDownloadChunk: (instanceId, operationId) => shardClient.takeSegmentedDownloadChunk(requireActorId(instanceId), instanceId, operationId),
    enqueue: (instanceId, events, dispatch) => {
      requireActorId(instanceId);
      void runQueuedTurn(instanceId, events, dispatch, mediaImportSignals.get(instanceId));
    },
    outcomes: turnOutcomes.stream,
    dispose: () => {
      if (state.disposal) return state.disposal;
      state.disposing = true;
      const instances = [...new Set([...actorIdByInstance.keys(), ...closedInstances.pendingInstances()])];
      const retirements = instances.map(instanceId => handle.destroyApp(instanceId));
      const attempt = Promise.allSettled([...retirements, retireRequestActor()]).then(results => {
        const request = results.pop()!;
        const failures = results.filter((result): result is PromiseRejectedResult => result.status === "rejected");
        const retryable = results.every((result, index) => result.status === "fulfilled" || closedInstances.actorFor(instances[index]!) !== undefined);
        if (request.status === "rejected") failures.push(request);
        turnOutcomes.complete();
        if (failures.length) {
          if (retryable) state.disposal = null;
          throw new PluginHandleRetirementError(failures.map(result => result.reason), retryable);
        }
      });
      state.disposal = attempt;
      return attempt;
    },
  };
  return handle;
}

/** 🔁️ Phase 9 of {@link loadPluginModule}: window-body refresh through `Event::SurfaceVisible` on the instance's actor. */
export function createRefreshUi(scope: PluginHandleScope, instances: ReturnType<typeof createInstanceTable>, ui: ReturnType<typeof createRetainedUiIntake>, jobs: ReturnType<typeof createSpawnedJobDriver>, drainTypedOperations: (instanceId: number) => Promise<void>) {
  const { shardClient, state, documentBindings, uiSurfaceByInstance,appIdByInstance,manifest } = scope;
  const { requireActorId, submitTurn } = instances;
  const { acceptUiPatches, explainUiIntakeFailure, ownedUiRefreshResponse } = ui;
  const { routeHostEffects } = jobs;
  /** 🔁️ H1-react item 2 — window-body refresh no longer goes through `AppCommand::RefreshUi`
   * (deleted, channel v12): it submits `Event::SurfaceVisible` directly and reads back whatever this
   * SAME turn's `TurnResult.uiPatches` produced (or the retained tree if nothing changed — the
   * `PatchTracker` on the guest side emits nothing for an unchanged body). Every requested window is
   * identified by its schema-owned body key; continuations drain until all surfaces missing from the
   * retained actor state publish their first patch. Panels use the same authored-body surface path. A refresh that fails while a
   * requested surface's last patch was refused by the intake shows that refusal in that surface only ({@link ../🧺️handle-ui-intake/rejection.ts}). */
  const refreshUi = async (instanceId: number, request: PluginUiRefreshRequest, control?: Readonly<{signal:AbortSignal}>): Promise<PluginUiRefreshResponse> => {
    if(control?.signal.aborted)throw control.signal.reason??new Error("staging.cancelled");
    const app=(manifest.apps as readonly AppDefinition[]).find(app=>app.id===appIdByInstance.get(instanceId));
    const events = uiRefreshSurfaceEvents(instanceId, request,(window,action)=>{
      const kindId=request.viewState.windowInstances?.find(instance=>instance.id===window)?.windowKindId;
      const kind=app?.windowKinds.find(kind=>kind.id===kindId);
      return app&&kind?resolveWindowActions(app,kind).find(entry=>entry.id===action)?.staging:undefined;
    });
    if (events.length === 0) return {};
    const actorId = requireActorId(instanceId);
    const activation = shardClient.captureActorActivation(actorId);
    const documentPort = documentBindings.get(instanceId)?.port;
    state.eventSeq += 1;
    const requestedSurfaceIds = new Set(events.map(event=>event.kind==="staged-form-requested"?(event.payload as {readonly surface:string}).surface:retainedSurfaceId(instanceId,(event.payload as {readonly surface:{readonly surface:string}}).surface.surface)));
    const pending = new Set(requestedSurfaceIds);
    const missingAtSubmission = (): ReadonlySet<string> => {
      const surfaces = uiSurfaceByInstance.get(instanceId);
      return new Set([...pending].filter((surfaceId) => {
        const surface = surfaces?.get(surfaceId);
        return !surface || surface.view.root === null;
      }));
    };
    const closeTurn = hopTrace.open("refresh.turn", { instanceId, events: events.length, requested: requestedSurfaceIds.size });
    let turnFault: { readonly reason: string; readonly surfaces?: readonly string[] } | undefined;
    const { effects, unfinished } = await (async () => {
      try {
        return await withTypedOperationCall(actorId, `refresh-ui#${instanceId}`, async (call) => {
          const effects: WireVariant[] = [];
          const cancellation = control ? { signal: control.signal, events: (request.forms ?? []).map(target => ({ kind: "surface-hidden" as const, payload: { surface: pluginSurfaceRef(instanceId, target.key) } })) } : undefined;
          let ingress: readonly ShardEventEnvelope[] = events;
          let continuations = 0;
          let patches = 0;
          let handoffs = 0;
          let unfinished = false;
          for (;;) {
            const resume = await serializeUiRefreshForActor(actorId, async () => {
              if (handoffs === 0 && control?.signal.aborted) throw control.signal.reason ?? new Error("staging.cancelled");
              activation.assertActive();
              const missing = missingAtSubmission();
              let stop = "idle";
              let owed = false;
              const settled = await settlePluginTurn(
                actorId,
                await submitTurn(actorId, ingress, { lane: "UserVisible", activation }),
                "UserVisible",
                missing,
                turn => acceptUiPatches(instanceId, turn),
                true,
                activation,
                call,
                pending,
                outcome => {
                  stop = outcome.stop;
                  owed = outcome.owed;
                  continuations += outcome.continuations;
                  patches += outcome.patches;
                },
                cancellation,
              );
              effects.push(...settled.effects);
              unfinished = wireTurnStatusTag(settled.status) === "more-work";
              for (const patch of settled.uiPatches) {
                const id = wirePatchSurfaceId(patch);
                if (id !== null) pending.delete(id);
              }
              if (stop === "sliced" && owed && pending.size > 0 && (missingAtSubmission().size > 0 || !effectsRequestOperationProgressV1(settled.effects))) return true;
              closeTurn({ stop, continuations, patches, handoffs, owedAtStop: owed });
              return false;
            });
            if (!resume) return { effects, unfinished };
            if (++handoffs + continuations >= PLUGIN_UI_CONTINUATION_LIMIT) throw new Error(`PluginRuntime: actor ${actorId} exhausted surface refresh handoffs (pending=${JSON.stringify([...pending])})`);
            ingress = [];
          }
        }, false);
      } catch (error) {
        const explained = explainUiIntakeFailure(instanceId, requestedSurfaceIds, error);
        const refusal = explained instanceof PluginUiIntakeRejectedError ? explained.cause : explained;
        if (refusal instanceof SurfaceRenderRefusedError) turnFault = refusal;
        else if (refusal instanceof SemioFaultError) turnFault = { reason: refusal.message };
        else if (!(explained instanceof PluginUiIntakeRejectedError)) throw explained;
        console.error(`refreshUi of instance ${instanceId} was refused by the program`, explained);
        return { effects: [] as WireVariant[], unfinished: false };
      } finally {
        closeTurn();
      }
    })();
    requireActorId(instanceId);
    activation.assertActive();
    const response = await hopTrace.timeAsync("refresh.project", { instanceId, windows: (request.windows ?? []).length, panels: (request.panels ?? []).length }, () =>
      ownedUiRefreshResponse(instanceId, actorId, request, routeHostEffects(instanceId, effects, documentPort ?? documentBindings.get(instanceId)?.port, "other", activation), turnFault),
    );
    if (unfinished) void drainTypedOperations(instanceId);
    return response;
  };
  return refreshUi;
}

/** 🔁️ Phase 10 of {@link loadPluginModule}: retains one completion's exact activation across evaluation, queueing and publication. */
export function createExtensionCompletionCapture(scope: PluginHandleScope, instances: ReturnType<typeof createInstanceTable>, ui: ReturnType<typeof createRetainedUiIntake>, jobs: ReturnType<typeof createSpawnedJobDriver>, drainTypedOperations: (instanceId: number) => Promise<void>) {
  const { shardClient, documentBindings, turnOutcomes } = scope;
  const { requireActorId, submitTurn } = instances;
  const { acceptUiPatches } = ui;
  const { routeHostEffects } = jobs;
  /** 🔁️ Retains one completion's exact activation across evaluation, queueing and publication. */
  const captureExtensionCompletion = (instanceId: number, req: bigint): PluginExtensionCompletion => {
    if (typeof req !== "bigint" || req <= 0n || req > 0xffffffffffffffffn) throw new Error("extension.request-id-invalid");
    const actorId = requireActorId(instanceId);
    const activation = shardClient.captureActorActivation(actorId);
    const documentPort = documentBindings.get(instanceId)?.port;
    let submitted = false;
    const assertActive = (): void => { requireActorId(instanceId); activation.assertActive(); };
    const complete = async (outcome: { readonly ok: Uint8Array } | { readonly fault: Uint8Array }): Promise<InvocationResponse> => {
      assertActive();
      if (submitted) throw new Error("extension.completion-already-submitted");
      submitted = true;
      const answer = "ok" in outcome ? outcome.ok : outcome.fault;
      if (answer.byteLength > GUEST_HOST_ANSWER_CEILING_BYTES) {
        throw new SemioFaultError({
          origin: "os", code: "extension.answer-too-large", severity: "error",
          message: `extension answer of ${answer.byteLength} B for request ${req} exceeds the ${GUEST_HOST_ANSWER_CEILING_BYTES}-byte host-answer ceiling`,
          scope: { instanceId: String(instanceId) }, retryable: false,
        });
      }
      const { prologue, terminal } = guestAnswerPages(answer);
      const events: ShardEventEnvelope[] = [
        ...prologue.map((page) => ({ kind: "http-chunk" as const, payload: { req, params: { bytes: Array.from(page), done: false } } })),
        { kind: "completed" as const, payload: { req, outcome: "ok" in outcome ? { tag: "ok", val: Array.from(terminal) } : { tag: "fault", val: Array.from(terminal) } } },
      ];
      noteGuestIngressV1(instanceId);
      return withTypedOperationCall(actorId, `extension-completion#${instanceId}`, (call) => serializeCommandIngressForActor(actorId, async () => {
        assertActive();
        const settled = await settlePluginTurn(
          actorId,
          await submitTurn(actorId, events, { activation }),
          "Interactive",
          new Set(),
          (turn) => { assertActive(); return acceptUiPatches(instanceId, turn); },
          true,
          activation,
          call,
        );
        assertActive();
        const frames: Uint8Array[] = [];
        const effects: WireVariant[] = [];
        for (const effect of routeHostEffects(instanceId, settled.effects, documentPort ?? documentBindings.get(instanceId)?.port, "other", activation)) {
          const frame = shellFrameBytes(effect, instanceId);
          if (frame) frames.push(frame);
          else effects.push(effect);
        }
        turnOutcomes.push({ instanceId, frames });
        if (wireTurnStatusTag(settled.status) === "more-work") void drainTypedOperations(instanceId);
        return invocationFromFrames(frames.map(decodeAppFrame), effects, "extension completion");
      }));
    };
    return Object.freeze({ instanceId, req, assertActive, complete });
  };
  return captureExtensionCompletion;
}

/** 🫙️ Completes each guest blob request on the activation that raised it and publishes what that turn asks of the shell. A
 * completion the instance can no longer take is reported on its outcome stream. */
function createGuestBlobServer(scope: PluginHandleScope, capture: ReturnType<typeof createExtensionCompletionCapture>) {
  return (instanceId: number, effect: { readonly tag?: string; readonly val?: unknown }): void => {
    const request = effect as GuestBlobEffect;
    const completion = capture(instanceId, request.val.req);
    void answerGuestBlob(guestBlobStore(), `guest:${scope.pluginId}`, request)
      .then(completion.complete)
      .then((response) => {
        if (response.requestedEffects?.length) scope.unsolicitedHostEffects.publish(instanceId, [...response.requestedEffects]);
      })
      .catch((error) => scope.turnOutcomes.push({ instanceId, error }));
  };
}

/** 📥️ Phase 11 of {@link loadPluginModule}: the inbound-call door of this handle's request actor. */
function createInboundInvoke(scope: PluginHandleScope, instances: ReturnType<typeof createInstanceTable>, requestActors: ReturnType<typeof createRequestActor>) {
  const { pluginId, shardClient, state } = scope;
  const { submitTurn } = instances;
  const { ensureRequestActor } = requestActors;
  let binding: { actorId: string; owner: ReturnType<typeof createRequestActorTimerOwner>; dispose: () => void } | undefined;
  const dispose = () => { binding?.dispose(); binding = undefined; };
  /** 📥️ The host half of the ABI's ONE inbound-call seam. `📜️.wit`'s `request-event` "replaces
   * `extension.invoke`, `artifact-compose`, the guest `io-run`/`io-sniff` exports … every 'someone
   * else calls INTO this actor' seam", answered by the `respond` effect — so a capability call is a
   * SHARD EVENT on the callee's own actor, not a second export. Until this existed, every React-side
   * extension invocation died at `extension.invoke-unavailable` before the guest was ever entered
   * (ticket 26/09/09/PROCEDURAL-3D-END-TO-END — eight boots of `meshes: 0`).
   *
   * 🚪️ The callee's actor is this handle's OWN request actor: an extension program declares no app,
   * so it never gets a `createApp` instance, and `Event::Request` needs none — the guest's turn loop
   * serves it out of the installed `ExtensionBundle`, which is actor-scoped. One actor per handle,
   * activated lazily on the first call and torn down with the handle.
   *
   * 📏️ `request` crosses as ONE contiguous `pack`, so it is refused past the guest's contiguous
   * ceiling rather than aborting its allocator (`🧮️memory/🟦️.ts`'s own header: a block the guest
   * refuses is a trap, not a fault). The ANSWER comes back inside a turn result and is bounded by the
   * same host-answer ceiling `captureExtensionCompletion` delivers against.
   *
   * @returns the guest's raw `respond` OK bytes; a `fault` arm is thrown as a {@link SemioFaultError}
   * carrying the guest's own decoded fault, so the caller's typed-refusal branch stays the one door. */
  const invoke = async (capability: string, request: Uint8Array | string, context?: PluginExtensionInvokeContext): Promise<Uint8Array> => {
    if (typeof capability !== "string" || capability.length === 0) throw new Error("extension.capability-required");
    const refuse = (code: string, message: string): SemioFaultError =>
      new SemioFaultError({ origin: "os", code, severity: "error", message, scope: { pluginId }, retryable: false });
    if (context?.signal?.aborted) throw refuse("extension.request-cancelled", "Extension request cancelled before guest activation");
    const payload = typeof request === "string" ? new TextEncoder().encode(request) : request;
    if (payload.byteLength > GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES) {
      throw refuse("extension.request-too-large", `${capability} request of ${payload.byteLength} B for ${pluginId} exceeds the ${GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES}-byte contiguous guest-request ceiling`);
    }
    let actorId: string;
    try { actorId = await ensureRequestActor(context?.signal); }
    catch (error) { if (context?.signal?.aborted) throw refuse("extension.request-cancelled", "Extension request cancelled before guest activation"); throw error; }
    if (context?.signal?.aborted) throw refuse("extension.request-cancelled", "Extension request cancelled before guest activation");
    const activation = shardClient.captureActorActivation(actorId);
    if (!binding) {
      const live = () => { try { activation.assertActive(); return !state.disposing; } catch { return false; } };
      const owner = createRequestActorTimerOwner(actorId, live, run => serializeCommandIngressForActor(actorId, run), id => submitTurn(actorId, [{ kind: "timer", payload: { id } }], { activation }));
      const unregister = registerOpeningLoss(actorId, () => { owner.dispose(); binding = undefined; });
      binding = { actorId, owner, dispose: () => { unregister(); owner.dispose(); } };
    }
    const owner = binding.owner;
    state.extensionRequestSeq += 1n;
    const req = state.extensionRequestSeq;
    let started = false;
    const operation = serializeCommandIngressForActor(actorId, async () => {
      started = true;
      owner.enter();
      let admitted = false;
      try { return await driveInboundRequest({
        req,
        capability,
        payload,
        originInstanceId: context?.originInstanceId ?? 0,
        signal: context?.signal,
        onProgress: context?.onProgress,
        timersPending: () => owner.pending() > 0,
        nextTimer: owner.next,
        submit: async (events) => {
          activation.assertActive();
          const turn = await submitTurn(actorId, events, { activation });
          if (events.some(event => event.kind === "request")) admitted = true;
          return turn;
        },
      }); } finally { if (admitted) owner.retire(req); owner.leave(); }
    });
    let removeAbort = () => {};
    const cancelled = context?.signal && new Promise<{ readonly status: "cancelled"; readonly turns: number }>(resolve => {
      const abort = () => { if (!started) resolve({ status: "cancelled", turns: 0 }); };
      context.signal!.addEventListener("abort", abort, { once: true });
      removeAbort = () => context.signal!.removeEventListener("abort", abort);
      if (context.signal!.aborted) abort();
    });
    let answer: Awaited<typeof operation>;
    try { answer = await (cancelled ? Promise.race([operation, cancelled]) : operation); } finally { removeAbort(); }
    activation.assertActive();
    if (answer.status === "cancelled") throw refuse("extension.request-cancelled", `extension request ${req} to ${pluginId} was cancelled after ${answer.turns} turn(s)`);
    if (answer.status === "unanswered") throw refuse("extension.request-unanswered", `extension ${pluginId} did not answer ${capability} after ${answer.turns} turns`);
    if ("fault" in answer.result) {
      const fault = decodeFaultFromWire(Array.from(answer.result.fault), decodePackValue);
      throw fault ? new SemioFaultError(fault) : refuse("extension.answer-not-a-fault", `extension ${pluginId} refused ${capability} with ${answer.result.fault.byteLength} undecodable bytes`);
    }
    if (answer.result.ok.byteLength > GUEST_HOST_ANSWER_CEILING_BYTES) throw refuse("extension.answer-too-large", `extension answer of ${answer.result.ok.byteLength} B exceeds the ${GUEST_HOST_ANSWER_CEILING_BYTES}-byte host-answer ceiling`);
    return answer.result.ok;
  };
  return { invoke, dispose };
}

/** 🔗️ Phase 12 of {@link loadPluginModule}: binds an actor-owned document message port to one instance. */
function createDocumentPortBinder(scope: PluginHandleScope, instances: ReturnType<typeof createInstanceTable>, ui: ReturnType<typeof createRetainedUiIntake>, jobs: ReturnType<typeof createSpawnedJobDriver>) {
  const { shardClient, closingInstances, actorIdByInstance, documentBindings, documentBindingGenerations, turnOutcomes } = scope;
  const { requireActorId, submitTurn } = instances;
  const { acceptUiPatches } = ui;
  const { routeHostEffects } = jobs;
  const bindDocumentPort = async (instanceId: number, source: PluginDocumentBindingV1): Promise<ActorDocumentMessagePortV1> => {
    const identity = Object.freeze({ runtimeKey: source.runtimeKey, clientInstanceId: source.clientInstanceId, scope: source.scope === null ? null : Object.freeze({ ...source.scope }) });
    const { current: sourceCurrent, send, merge: receiveMerge, prepared } = source;
    const actorId = requireActorId(instanceId);
    const activation = shardClient.captureActorActivation(actorId);
    const previous = documentBindings.get(instanceId);
    if (previous && !previous.port.closing) throw new Error("actor-document-control.binding-live");
    if (previous) await releaseActorDocumentBindingV1(previous);
    if (documentBindings.get(instanceId) !== previous) throw new Error("actor-document-control.binding-collision");
    requireActorId(instanceId);
    activation.assertActive();
    const bindingGeneration = (documentBindingGenerations.get(instanceId) ?? 0n) + 1n;
    const current = () => !closingInstances.has(instanceId) && actorIdByInstance.get(instanceId) === actorId && sourceCurrent();
    const settle = (events: readonly ShardEventEnvelope[]) => withTypedOperationCall(actorId, `document-port#${instanceId}`, (call) => serializeCommandIngressForActor(actorId, async () => {
      activation.assertActive();
      return settlePluginTurn(actorId, await submitTurn(actorId, events, { activation }), "Interactive", new Set(), turn => acceptUiPatches(instanceId, turn), true, activation, call);
    }), false);
    const controlOutbound: Uint8Array[] = [];
    const binding = new ActorDocumentBindingV1({ ...identity, actorId, activationGeneration: activation.activationGeneration, instanceId }, bindingGeneration, {
      current,
      assertActive: () => activation.assertActive(),
      limits: { messageBytes: BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES, pendingBytes: DOCUMENT_BACKBONE_RETENTION_LIMITS.maximumBytes, pendingMessages: DOCUMENT_BACKBONE_RETENTION_LIMITS.maximumMessages },
      send,
      takeControlOutbound: () => controlOutbound.splice(0),
      exchange: async command => {
        controlOutbound.length = 0;
        const result = await settle([{ kind: "message", payload: { source: { tag: "shell", val: instanceId }, payload: Array.from(encodeDocumentBackboneControlV1(command)) } }]);
        const { receipts, unsolicited } = splitDocumentBackboneControlTurnV1(result.effects.flatMap(effect => {
          const bytes = shellFrameBytes(effect, instanceId);
          if (bytes) return [bytes];
          const message = effect.tag === "send-message" ? effect.val as { target?: WireVariant; payload?: unknown } | undefined : undefined;
          if (message?.target?.tag !== "backbone") return [];
          if (message.target.val !== binding.port.uri) throw new Error("actor-document-port.foreign-uri");
          controlOutbound.push(documentPortHotBytes(message.payload));
          return [];
        }));
        if (unsolicited.length > 0) turnOutcomes.push({ instanceId, frames: [...unsolicited] });
        return receipts;
      },
      deliver: async payload => {
        const result = await settle([{ kind: "message", payload: { source: { tag: "backbone", val: binding.port.uri }, payload: Array.from(documentPortHotBytes(payload)) } }]);
        if (!current()) return;
        const frames = routeHostEffects(instanceId, result.effects, binding.port, "other", activation).flatMap(effect => {
          const bytes = shellFrameBytes(effect, instanceId);
          return bytes ? [bytes] : [];
        });
        const values = frames.map(decodeAppFrame);
        const failed = values.find(value => "Error" in value);
        if (failed && "Error" in failed) throw new Error(faultDisplayMessage(failed.Error.fault, decodePackValue));
        const merge = values.find(value => "MergeReport" in value);
        const conflicts = values.find(value => "Conflicts" in value);
        if (merge || conflicts) receiveMerge?.(conflicts && "Conflicts" in conflicts ? decodeConflictsFromWire(conflicts.Conflicts.conflicts, decodePackValue) : null, merge && "MergeReport" in merge ? decodeMergeReportFromWire(merge.MergeReport.report, decodePackValue) : null);
        turnOutcomes.push({ instanceId, frames });
      },
    });
    documentBindings.set(instanceId, binding);
    documentBindingGenerations.set(instanceId, bindingGeneration);
    return bindActorDocumentV1(binding, prepared, (retirement) => {
      if (retirement !== null) console.error("[plugin-runtime] a document port that failed to bind could not be retired", binding.port.uri, retirement.error);
      else if (documentBindings.get(instanceId) === binding) documentBindings.delete(instanceId);
    });
  };
  return bindDocumentPort;
}

/** 📥️ Sends a read request to the mounted actor while retaining its normal turn effects. */
function createInstanceQuery(
  scope: PluginHandleScope,
  instances: ReturnType<typeof createInstanceTable>,
  ui: ReturnType<typeof createRetainedUiIntake>,
  jobs: ReturnType<typeof createSpawnedJobDriver>,
): NonNullable<PluginWasmHandle["queryInstance"]> {
  const { shardClient, state, documentBindings } = scope;
  const { requireActorId, submitTurn } = instances;
  return async (instanceId, capability, payload, signal) => {
    if (signal.aborted || capability.length === 0 || payload.byteLength > GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES) return undefined;
    const actorId = requireActorId(instanceId);
    const activation = shardClient.captureActorActivation(actorId);
    const req = ++state.extensionRequestSeq;
    return serializeCommandIngressForActor(actorId, async () => {
      if (signal.aborted || requireActorId(instanceId) !== actorId) return undefined;
      const port = documentBindings.get(instanceId)?.port.acquireTurn();
      try {
        const answer = await driveInboundRequest({
          req, capability, payload, originInstanceId: instanceId, signal,
          submit: (events) => withTypedOperationCall(actorId, `document-query#${instanceId}`, async (call) => {
            activation.assertActive();
            const initial = await submitTurn(actorId, events, { lane: "UserVisible", activation });
            const settled = await settlePluginTurn(actorId, initial, "UserVisible", new Set(), (turn) => ui.acceptUiPatches(instanceId, turn), false, activation, call);
            jobs.publishBackgroundTurn(instanceId, settled.effects.filter((effect) => effect.tag !== "respond"), port ?? undefined, "document-query", false, activation);
            return settled;
          }, false),
        });
        activation.assertActive();
        if (signal.aborted || answer.status !== "answered" || !("ok" in answer.result)) return undefined;
        return answer.result.ok.byteLength <= GUEST_HOST_ANSWER_CEILING_BYTES ? answer.result.ok : undefined;
      } finally {
        port?.release();
      }
    }, "UserVisible");
  };
}

/** 🐚️ Acquires a real actor through `ActivationRegistry`/`ShardClient` (replacing the deleted
 * `acquirePluginModule`/`PluginModuleLease` per-plugin Worker lease — design-runtime.md §3) and
 * adapts it exactly like the old wasm-Worker handle: `dispose()` disposes this instance's worker-side
 * actor entry via `ShardClient.dispose` (not a `LeasePool` release — there is no shared module lease
 * to refcount anymore, one actor belongs to exactly one instance).
 *
 * 🪪️ `pluginId` is the PROGRAM id every host structure keys this module by; `manifestPluginId` is the plugin id its own
 * descriptor must name. They differ only for a hub document's catalog-resolved program (`🌎️hub-source/🔍️resolution`),
 * which runs beside the device's own program of the same plugin. */
export type PreparedPluginModule = { readonly handle: PluginWasmHandle; publish(): void };
const preparedPublications = new WeakMap<PreparedPluginModule, ManifestPublicationV1>();
const handlePublications = new WeakMap<PluginWasmHandle, ManifestPublicationV1>();
const handleActivity = new WeakMap<PluginWasmHandle, { readonly busy: () => boolean; readonly idle: Set<() => void> }>();

/** 📥️ Reports whether this exact handle owns applications or inbound requests. */
export function pluginHandleHasActiveWorkV1(handle: PluginWasmHandle): boolean {
  return handleActivity.get(handle)?.busy() ?? false;
}

/** 🔔️ Observes application and inbound request activity settling on this exact handle. */
export function onPluginHandleWorkIdleV1(handle: PluginWasmHandle, listener: () => void): () => void {
  const state = handleActivity.get(handle);
  state?.idle.add(listener);
  return () => { state?.idle.delete(listener); };
}

/** 🔁️ Claims exact predecessors for a set of locally prepared modules and the registrations of the handles withdrawn with them. */
export function capturePreparedPluginModuleBatchV1(modules: readonly PreparedPluginModule[], predecessors?: readonly (PluginWasmHandle | undefined)[], withdrawals: readonly PluginWasmHandle[] = []): ManifestPublicationBatchV1 {
  const publications = modules.map(module => {
    const publication = preparedPublications.get(module);
    if (!publication) throw new Error("plugin-publication.unknown-owner");
    return publication;
  });
  const publicationOf = (handle: PluginWasmHandle): ManifestPublicationV1 => {
    const publication = handlePublications.get(handle);
    if (!publication) throw new Error("plugin-publication.unknown-predecessor");
    return publication;
  };
  return captureManifestPublicationBatchV1(publications, predecessors?.map(handle => handle && publicationOf(handle)), withdrawals.map(publicationOf));
}

/** 🧰️ Builds a handle without publishing its activation entry. */
export async function preparePluginModule(pluginId: string, moduleUrl: string, signal?: AbortSignal, manifestPluginId: string = pluginId): Promise<PreparedPluginModule> {
  const { manifest, runtime: registry, entry } = await resolvePluginDescriptorAndEntry(pluginId, moduleUrl, signal, manifestPluginId);
  const publication = createManifestPublication(registry, entry);
  const scope = createPluginHandleScope(pluginId, manifest, registry);
  let activeInvocations = 0;
  const activity = {
    busy: () => activeInvocations > 0 || scope.actorIdByInstance.size > 0 || scope.closingInstances.size > 0,
    idle: new Set<() => void>(),
  };
  const notifyIdle = () => {
    if (activity.busy()) return;
    for (const listener of [...activity.idle]) {
      try { listener(); } catch (error) { console.error("plugin work idle listener failed", error); }
    }
  };
  const instances = createInstanceTable(scope, notifyIdle);
  const ui = createRetainedUiIntake(scope, instances);
  const requestActors = createRequestActor(scope, () => publication.published());
  const inbound = createInboundInvoke(scope, instances, requestActors);
  const ownedRequestActors = { ...requestActors, retireRequestActor: async () => { inbound.dispose(); await requestActors.retireRequestActor(); } };
  const jobs = createSpawnedJobDriver(scope, instances, ui, { drainTypedOperations: (instanceId) => turns.drainTypedOperations(instanceId) });
  const turns = createTurnPump(scope, instances, ui, jobs);
  const mediaImportSignals = new Map<number, AbortSignal>();
  const handle = createKernelHandle(scope, instances, ui, ownedRequestActors, turns, jobs, mediaImportSignals, () => publication.published(), () => trackRequest.settled());

  const release = async () => {
    publication.beginDispose();
    await handle.dispose();
    publication.release();
  };
  const richHandle = await adaptPluginHandle(pluginId, { handle, release: async () => {
    try {
      await release();
      retirement.release();
    } catch (error) {
      retirement.retire(release, { defer: true, canRetry: failure => failure instanceof PluginHandleRetirementError && failure.retryable });
      throw error;
    }
  } }, instances.requireActorId);
  const importAppMedia = richHandle.importAppMedia;
  /** 📥️ Supplies cancellation only during MediaIn's synchronous enqueue. The queued turn retains the signal until it settles. */
  const importMedia: typeof importAppMedia = importAppMedia && (async (instanceId, port, descriptor, data, signal) => {
    if (signal === undefined) return importAppMedia(instanceId, port, descriptor, data);
    signal.throwIfAborted();
    if (mediaImportSignals.has(instanceId)) throw new Error("natural-file.import-admission-busy");
    mediaImportSignals.set(instanceId, signal);
    try {
      return importAppMedia(instanceId, port, descriptor, data);
    } finally {
      mediaImportSignals.delete(instanceId);
    }
  });

  const { openNaturalSource, sendNaturalSourceAction } = createNaturalSourceRuntimeV1({
    openInstance: handle.openNaturalSourceInstance, destroyInstance: (instanceId) => handle.destroyApp(instanceId),
    holdLane: turns.holdNaturalSourceLane, yieldTurn: yieldPluginUiContinuation, now: () => performance.now(),
  });

  const refreshUi = createRefreshUi(scope, instances, ui, jobs, turns.drainTypedOperations);
  const captureExtensionCompletion = createExtensionCompletionCapture(scope, instances, ui, jobs, turns.drainTypedOperations);
  scope.guestBlobs.serve = createGuestBlobServer(scope, captureExtensionCompletion);
  Object.assign(scope.linkedReads, createLinkedReadServer({
    capture: captureExtensionCompletion,
    publish: (instanceId, response) => { if (response.requestedEffects?.length) scope.unsolicitedHostEffects.publish(instanceId, [...response.requestedEffects]); },
    report: (instanceId, error) => scope.turnOutcomes.push({ instanceId, error }),
  }));
  const invoke: typeof inbound.invoke = (...args) => trackRequest(async () => {
    activeInvocations++;
    try { return await inbound.invoke(...args); }
    finally {
      activeInvocations--;
      notifyIdle();
    }
  });
  const bindDocumentPort = createDocumentPortBinder(scope, instances, ui, jobs);
  const queryInstance = createInstanceQuery(scope, instances, ui, jobs);

  const retirement = detachedPluginRetirements.reserve();
  const prepared: PreparedPluginModule = {
    handle: { ...richHandle, committed: turns.commitOrder.committed, commitSettled: turns.commitOrder.settled, commitHold: turns.commitOrder.hold, commitTurn: turns.commitOrder.turn, calmAfterLoad: turns.calmAfterLoad, importAppMedia: importMedia, openNaturalSource, sendNaturalSourceAction, openOriginalMediaIngress: turns.openOriginalMediaIngress, hostDocumentCancellationSignal: jobs.hostDocumentCancellationSignal, refreshUi, captureExtensionCompletion, invoke, queryInstance, bindDocumentPort, subscribeSpawnedJobProgress: jobs.subscribeSpawnedJobProgress, subscribeUnsolicitedHostEffects: scope.unsolicitedHostEffects.subscribe,acquireOwnedUiSurface:ui.acquireOwnedUiSurface },
    publish: () => publication.publish(),
  };
  const trackRequest = createPluginActivity(prepared.handle, () =>
    scope.actorIdByInstance.size > 0 || scope.openingInstances.size > 0 || scope.retiringInstances.size > 0 || scope.state.disposing,
  );
  preparedPublications.set(prepared, publication);
  handlePublications.set(prepared.handle, publication);
  handleActivity.set(prepared.handle, activity);
  return prepared;
}

/** 🔌️ Prepares and publishes an ordinary plugin load. */
export async function loadPluginModule(pluginId: string, moduleUrl: string, signal?: AbortSignal, manifestPluginId: string = pluginId): Promise<PluginWasmHandle> {
  const prepared = await preparePluginModule(pluginId, moduleUrl, signal, manifestPluginId);
  if (signal?.aborted) { await prepared.handle.dispose(); signal.throwIfAborted(); }
  try { prepared.publish(); } catch (error) { await prepared.handle.dispose(); throw error; }
  return prepared.handle;
}
//#endregion 🔖️plugin-runtime
