import { readDocumentFrontier } from "../../📥️local-frontier/🟦️.ts";
import { wgpuNaturalBackgroundLiveV1 } from "../../📥️natural-action-lane/🟦️.ts";
import { collectWgpuOpeningTurns, createWgpuActorTimers, registerWgpuActorTimers, wgpuOpeningTimerQuiet } from "../../⏱️timers/🟦️.ts";
/** 🔌️ The plugin handle: app creation and destruction, actions, rendering, codec access and disposal.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | loadPluginModule}: each function builds one group of the handle's closure state and helpers and returns them for the later groups. */
import { inspectWgpuPortableArchiveV1 } from "./portable-archive.ts";
import { activationReasonForAppId, type AppDefinition } from "@semio-tech/framework";
import { AppChannelClient, faultDisplayMessage } from "@semio-tech/framework/app-channel";
import { type AppFrameValue, decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { decodePackValue, decodePackWire, encodePackValue } from "@semio-tech/framework/packs";
import { decodeCausalEnvelopeBatch } from "@semio-tech/framework-replication";
import { completeWgpuDownload, retireWgpuDownloads, takeWgpuDownloads, operationCompletionPublication, performInvocation, stashOperationPublication, takeOperationPublications, takeWgpuSettlements, wgpuEphemeralSnapshot, type WgpuPluginHandle } from "../../🧾️typed-operations-and-handle/🟦️.ts";
import { declareWgpuBootSubphase, jsonEffects } from "../../🎛️contributions-and-effects/🟦️.ts";
import { submitActorWork } from "../../🧵️shard-and-actor-calls/🟦️.ts";
import { retireWgpuOwnedUiInstanceLifecycle, settleInstanceLifecycle, WgpuOwnedUiInstanceRoute } from "../../🍽️ui-intake-and-route/🟦️.ts";
import { coerceTurnResult } from "../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import { DEFAULT_SHARD_BUDGET } from "@semio-tech/framework-actor/shard-runtime";
import { settleFailedInstanceOpen } from "@semio-tech/framework-actor/shard-client/heartbeat";
import { mediaTransportPort } from "@semio-tech/framework-os/modules/renderer/engine/media/channel";
import { agentGuestPortsV1, answerAgentGuestCallV1 } from "../../../../../🧱️elements/🏛️ShellHost/🌉️agent-artifact-route/📖️guest-calls/🟦️.ts";
import type { acquirePluginDescriptor, createInstanceBookkeeping } from "../🪪️descriptor-and-instance-state/🟦️.ts";
import type { createRenderSurface, createTurnDrivers } from "../🖼️render-and-turn-drivers/🟦️.ts";
import type { createExtensionCompletion, createRequestActor } from "../📞️extension-and-request-actors/🟦️.ts";
import type { createContributionsAndBackbone } from "../🧲️contributions-and-backbone/🟦️.ts";
import { globalInstanceIds } from "./🧰️module-instance-ids/🟦️.ts";
import { createClosedPluginInstances, PluginHandleRetirementError } from "../../../../../🧱️elements/🔌️PluginRuntime/🪢️handle-scope/detached-retirement.ts";

/** 🧷️ Assembles the plugin handle over the closure state of the earlier groups. */
export function buildPluginHandle({ pluginId, manifest, packageId, componentSha256, state, actorIdByInstance, closingInstances, registry, shardClient, lifecycleByInstance, executeFor, uiRouteByInstance, channelHandle, channelRequests, channelByInstance, openingInstances, retiringInstances, releaseInstance, requireChannel, renderSurface, requireActorId, deliverTimer, captureExtensionCompletion, invoke, dispatchInvokeExtension, pushScopedContributions, documentBackbone, receiveDocumentBackbone, codecActorId, retireRequestActor, retireInvocations, turnOutcomes, adoptHostDocumentEffect, takeAttributedDocumentEffect, acknowledgeHostDocumentOutcome, notifyHostDocumentProgress, retireHostDocumentEffects, naturalLanes, naturalSender, linkedReads }: { readonly pluginId: string; readonly naturalSender?: WgpuPluginHandle["sendNaturalSourceAction"];  readonly linkedReads?: { admit(instanceId: number, pluginId: string, appId: string): void; retire(instanceId: number): void } } & Pick<Awaited<ReturnType<typeof acquirePluginDescriptor>>, "manifest" | "packageId" | "componentSha256" | "registry" | "shardClient"> & Pick<ReturnType<typeof createInstanceBookkeeping>, "state" | "actorIdByInstance" | "closingInstances" | "lifecycleByInstance" | "executeFor" | "uiRouteByInstance" | "channelRequests" | "channelByInstance" | "openingInstances" | "retiringInstances" | "releaseInstance" | "requireChannel" | "requireActorId" | "codecActorId"> & Pick<ReturnType<typeof createTurnDrivers>, "channelHandle" | "turnOutcomes" | "deliverTimer" | "adoptHostDocumentEffect" | "takeAttributedDocumentEffect" | "acknowledgeHostDocumentOutcome" | "notifyHostDocumentProgress" | "retireHostDocumentEffects" | "naturalLanes"> & Pick<ReturnType<typeof createRenderSurface>, "renderSurface"> & Pick<ReturnType<typeof createExtensionCompletion>, "captureExtensionCompletion"> & Pick<ReturnType<typeof createRequestActor>, "invoke" | "dispatchInvokeExtension" | "retireRequestActor" | "retireInvocations"> & Pick<ReturnType<typeof createContributionsAndBackbone>, "pushScopedContributions" | "documentBackbone" | "receiveDocumentBackbone">) {
  const downloadListeners = new Set<(instanceId: number) => void>();
  const timerOwners = new Map<number, () => void>();
  const closedInstances = createClosedPluginInstances();
  const handle: WgpuPluginHandle = {
    ...(naturalSender ? { sendNaturalSourceAction: naturalSender } : {}),
    pluginId,
    manifest,
    packageId,
    componentSha256,
    createApp: (appId) => {
      if (state.disposing) return Promise.reject(new Error("wgpu-plugin-handle.closed"));
      const registration = registry.manifestFor(pluginId);
      if (!registration) return Promise.reject(new Error("plugin-publication.unavailable"));
      const instanceId = globalInstanceIds.next;
      globalInstanceIds.next += 1;
      const actorId = `${pluginId}#${instanceId}`;
      actorIdByInstance.set(instanceId, actorId);
      try { linkedReads?.admit(instanceId, pluginId, appId); }
      catch (error) { actorIdByInstance.delete(instanceId); return Promise.reject(error); }
      const requireOpening = (): void => {
        if (state.disposing || closingInstances.has(instanceId) || actorIdByInstance.get(instanceId) !== actorId) throw new Error("wgpu-plugin-handle.closed");
        if (registry.manifestFor(pluginId) !== registration) throw new Error("plugin-publication.unavailable");
      };
      const opening = Promise.resolve().then(async () => {
        requireOpening();
        const phase = declareWgpuBootSubphase(`shell-boot:create-app:${pluginId}`);
        try {
        await registry.activate(pluginId, actorId, activationReasonForAppId(appId), appId);
        requireOpening();
        state.eventSeq += 1;
        const lifecycle = shardClient.captureInstanceLifecycle(actorId, instanceId);
        lifecycleByInstance.set(instanceId, lifecycle);
        const execute = executeFor(actorId);
        const activation = lifecycle.activation;
        const live = () => {
          if (!wgpuNaturalBackgroundLiveV1(actorIdByInstance.get(instanceId) === actorId && lifecycleByInstance.get(instanceId) === lifecycle, state.disposing, closingInstances.has(instanceId), naturalLanes.retiring(instanceId))) return false;
          try { activation.assertActive(); return true; } catch { return false; }
        };
        const timers = createWgpuActorTimers(live, id => deliverTimer(instanceId, actorId, activation, id), error => { if (live()) turnOutcomes.push({ instanceId, error }); });
        timerOwners.set(instanceId, registerWgpuActorTimers(actorId, timers));
        const opened = coerceTurnResult(await execute(() => lifecycle.open({ appId, purpose: { tag: "ordinary" }, actor: "local", config: [], assets: [], capabilities: [], quotas: Array.from(encodePackValue({})) }, DEFAULT_SHARD_BUDGET)));
        const openingTurns = await collectWgpuOpeningTurns(opened, timers, {
          check: requireOpening,
          captured: () => lifecycle.pendingReceipt !== null,
          more: turn => (typeof turn.status === "string" ? turn.status : (turn.status as { tag?: string } | undefined)?.tag) === "more-work",
          quiet: turn => wgpuOpeningTimerQuiet(turn, timers.pending() > 0),
          poll: async () => coerceTurnResult(await execute(() => lifecycle.poll(DEFAULT_SHARD_BUDGET))),
          pollTimer: async id => coerceTurnResult(await execute(() => lifecycle.pollTimer(id, DEFAULT_SHARD_BUDGET))),
        });
        const captured = lifecycle.pendingReceipt;
        if (!captured || captured.kind !== "captured" || !lifecycle.lifetime) throw new Error("wgpu-ui.native-lifetime-required");
        const route = new WgpuOwnedUiInstanceRoute(lifecycle);
        uiRouteByInstance.set(instanceId, route);
        requireOpening();
        await settleInstanceLifecycle(lifecycle, route, openingTurns, execute, instanceId);
        requireOpening();
        const channel = new AppChannelClient(channelHandle, channelRequests, instanceId, appId);
        channel.onOperationCompleted(completion => {
          if (closingInstances.has(instanceId) || actorIdByInstance.get(instanceId) !== actorId || state.disposing) return;
          stashOperationPublication(instanceId, operationCompletionPublication(completion));
          if (completion.operation !== undefined && completeWgpuDownload(instanceId, completion.operation)) {
            for (const listener of downloadListeners) listener(instanceId);
          }
        });
        channelByInstance.set(instanceId, channel);
        timers.opened();
        return instanceId;
        } finally {
          phase.leave();
        }
      });
      openingInstances.set(instanceId, opening);
      const forget = (): void => { if (openingInstances.get(instanceId) === opening) openingInstances.delete(instanceId); };
      return opening.then((value) => { forget(); return value; }, (error) => {
        forget();
        return settleFailedInstanceOpen(error, () => (retiringInstances.has(instanceId) ? Promise.resolve() : handle.destroyApp(instanceId)));
      });
    },
    /** 🧹 Retires one instance. An instance whose `open` never produced a lifetime owns NO retained UI
     * — there is nothing to retire, only an actor to cancel — so a missing route joins the missing
     * lifecycle branch instead of throwing. Throwing here is what turned every guest first-step trap
     * into `create_app promise failed: wgpu-ui.native-owner-required` at the shell boundary: the
     * failed-open cleanup below awaits this call, and its rejection replaced the real cause. */
    destroyApp: (instanceId) => {
      const previous = retiringInstances.get(instanceId);
      if (previous) return previous;
      const actorId = closedInstances.actorFor(instanceId) ?? actorIdByInstance.get(instanceId);
      if (!actorId) return Promise.resolve();
      const naturalRetirement = naturalLanes.retire(instanceId);
      void naturalRetirement.catch(() => {});
      closingInstances.add(instanceId);
      retireInvocations(instanceId);
      const retirement = Promise.resolve().then(() => closedInstances.release(instanceId, actorId, async () => {
        const opening = openingInstances.get(instanceId);
        await opening?.then(() => {}, () => {});
        if (actorIdByInstance.get(instanceId) !== actorId) throw new Error("plugin-retirement.owner-changed");
        await naturalRetirement;
        linkedReads?.retire(instanceId);
        timerOwners.get(instanceId)?.();
        timerOwners.delete(instanceId);
        retireWgpuDownloads(instanceId);
        retireHostDocumentEffects(instanceId);
        channelByInstance.get(instanceId)?.dispose();
        const lifecycle = lifecycleByInstance.get(instanceId);
        const route = uiRouteByInstance.get(instanceId);
        if (lifecycle && route) await retireWgpuOwnedUiInstanceLifecycle(lifecycle, route, executeFor(actorId));
      }, () => {
        registry.cancel(actorId);
        releaseInstance(instanceId, actorId);
        takeWgpuSettlements(instanceId);
      }));
      retiringInstances.set(instanceId, retirement);
      const forget = (): void => { if (retiringInstances.get(instanceId) === retirement) retiringInstances.delete(instanceId); };
      void retirement.then(forget, forget);
      return retirement;
    },
    handleAction: (instanceId, invocation, viewState, dispatch) => performInvocation(requireChannel(instanceId), instanceId, invocation, viewState, dispatch),
    handleCommand: (instanceId, invocation, viewState, dispatch) => performInvocation(requireChannel(instanceId), instanceId, invocation, viewState, dispatch),
    render: (instanceId, surfaceId, bodyKey, viewState) => renderSurface(instanceId, surfaceId, bodyKey, viewState).then((result) => result.node),
    renderDocument: (instanceId, surfaceId, bodyKey, viewState) => renderSurface(instanceId, surfaceId, bodyKey, viewState).then((result) => JSON.stringify({ document: result.document, effects: jsonEffects(result.effects) })),
    ...mediaTransportPort((instanceId) => { requireActorId(instanceId); return requireChannel(instanceId); }),
    readDecodedState: (instanceId, query) => requireChannel(instanceId).readDecodedState(query),
    inspectPortableArchive: async (appId, archive, signal, progress) => {
      const app = manifest.apps.find(candidate => candidate.id === appId);
      if (!app) throw new Error("wgpu-archive.app-unavailable");
      const adapter = {
        createApp: handle.createApp, destroyApp: handle.destroyApp, readDecodedState: handle.readDecodedState,
        loadAppDocumentArchive: (instance: number, value: ReturnType<typeof decodeDocumentArchiveBytes>, abort?: AbortSignal, report?: (status: { completed: number; total: number }) => void) => requireChannel(instance).loadDocumentArchive(value, abort, report),
      };
      return inspectWgpuPortableArchiveV1(adapter, app as unknown as AppDefinition, archive, signal, progress);
    },
    readDocumentFrontier: async (instanceId, signal) => {
      const actor = requireActorId(instanceId);
      const channel = requireChannel(instanceId);
      const current = () => !state.disposing && !closingInstances.has(instanceId) && actorIdByInstance.get(instanceId) === actor && channelByInstance.get(instanceId) === channel;
      return readDocumentFrontier(channel, instanceId, current, signal);
    },
    readAppDocumentIdentity: async (instanceId) => {
      requireActorId(instanceId);
      const identity = await requireChannel(instanceId).readDocumentIdentity();
      return { appInstanceId: identity.app_instance_id, parentDocumentId: identity.parent_document_id, baseRevision: identity.base_revision.toString() };
    },
    captureExtensionCompletion,
    captureDocumentOriginalCompletion: captureExtensionCompletion,
    retireHostDocumentEffects,
    subscribeWgpuDownloads: listener => {
      if (state.disposing) throw new Error("wgpu-plugin-handle.closed");
      downloadListeners.add(listener);
      return () => { downloadListeners.delete(listener); };
    },
    takeWgpuDownloads: instanceId => actorIdByInstance.has(instanceId) && !closingInstances.has(instanceId) ? takeWgpuDownloads(instanceId) : [],
    takeSegmentedDownloadChunk: (instanceId, operation) => shardClient.takeSegmentedDownloadChunk(requireActorId(instanceId), instanceId, operation),
    retireSegmentedDownload: (instanceId, operation) => shardClient.retireSegmentedDownload(requireActorId(instanceId), instanceId, operation),
    invoke,
    dispatchInvokeExtension,
    pushScopedContributions,
    contextMenu: (instanceId, request) => requireChannel(instanceId).contextMenu(request),
    readWindowConfigPacks: (instanceId) => requireChannel(instanceId).readWindowConfigs(),
    loadWindowConfigPack: (instanceId, entry) => requireChannel(instanceId).loadWindowConfig(entry),
    documentBackbone,
    receiveDocumentBackbone,
    applyMutations: async (instanceId, operations) => {
      const frames = await requireChannel(instanceId).applyEnvelopes(decodeCausalEnvelopeBatch(Array.from(operations), { encode: encodePackValue, decode: decodePackValue }));
      const failed = frames.find((frame) => "Error" in frame);
      if (failed && "Error" in failed) throw new Error(faultDisplayMessage(failed.Error.fault, decodePackValue));
    },
    importAppMedia: async (instanceId, port, descriptor, data) => {
      const frames = await requireChannel(instanceId).mediaIn(port, descriptor, data);
      const failed = frames.find((frame): frame is Extract<AppFrameValue, { readonly Error: unknown }> => "Error" in frame);
      if (failed) throw new Error(`importAppMedia failed: ${faultDisplayMessage(failed.Error.fault, decodePackValue)}`);
      if (!frames.some((frame) => "Done" in frame)) throw new Error("importAppMedia failed: missing completion receipt");
    },
    adoptHostDocumentEffect,
    takeAttributedDocumentEffect,
    acknowledgeHostDocumentOutcome,
    notifyHostDocumentProgress,
    loadAppDocumentArchive: (instanceId, archive, signal, progress) => requireChannel(instanceId).loadDocumentArchive(decodeDocumentArchiveBytes(archive), signal, progress),
    inspectAppDocumentArchive: (instanceId, archive, signal, progress) => requireChannel(instanceId).inspectDocumentArchive(decodeDocumentArchiveBytes(archive), signal, progress),
    readAppDocumentReplayCoverage: (instanceId, documentId, inspectionOperation, frames, signal, progress) => requireChannel(instanceId).readDocumentReplayCoverage(documentId, inspectionOperation, frames, signal, progress),
    readAppDocumentArchive: async (instanceId, signal, progress) => encodeDocumentArchiveBytes(await requireChannel(instanceId).readDocumentArchive(signal, progress)),
    readHistory: async (instanceId) => {
      const frames = await requireChannel(instanceId).readHistory();
      const snapshot = frames.find((frame): frame is Extract<AppFrameValue, { readonly HistorySnapshot: unknown }> => "HistorySnapshot" in frame);
      if (snapshot) return decodePackWire(new Uint8Array(snapshot.HistorySnapshot.history_patch), "readHistory.historyPatch");
      const failed = frames.find((frame): frame is Extract<AppFrameValue, { readonly Error: unknown }> => "Error" in frame);
      throw new Error(failed ? faultDisplayMessage(failed.Error.fault, decodePackValue) : `readHistory(${instanceId}): no HistorySnapshot among ${frames.length} reply frame(s)`);
    },
    answerGuestCall: (instanceId, artifactRef, command, operation) =>
      answerAgentGuestCallV1({ pluginId, ...agentGuestPortsV1(requireChannel), readHistory: (id) => handle.readHistory(id) as Promise<never>, readAppDocumentIdentity: (id) => requireChannel(id).readDocumentIdentity(), ...mediaTransportPort(requireChannel) }, { pluginId, instanceId, artifactRef }, command, operation),
    previewOutput: async (instanceId, request) => {
      const frames = await requireChannel(instanceId).previewCommand(request);
      const failed = frames.find((frame): frame is Extract<AppFrameValue, { readonly Error: unknown }> => "Error" in frame);
      if (failed) throw new Error(faultDisplayMessage(failed.Error.fault, decodePackValue));
      const emit = frames.find((frame): frame is Extract<AppFrameValue, { readonly Emit: unknown }> => "Emit" in frame);
      return emit && emit.Emit.output.length > 0 ? decodePackValue(Uint8Array.from(emit.Emit.output)) : null;
    },
    ephemeralSnapshot: (instanceId) => wgpuEphemeralSnapshot(channelByInstance.get(instanceId)?.ephemeral() ?? null),
    takeOperationPublications,
    takeOperationSettlements: instanceId => actorIdByInstance.has(instanceId) ? takeWgpuSettlements(instanceId) : { receipts: [], overflow: false },
    codec: async (request) => {
      const actorId = codecActorId();
      const answer = await submitActorWork(actorId, () => shardClient.codec(actorId, request));
      if ("fault" in answer) throw new Error(`actor-codec.${request.operation}(${request.artifactKind}): ${faultDisplayMessage(Array.from(answer.fault), decodePackValue)}`);
      return answer.ok;
    },
    dispose: () => {
      if (state.disposal) return state.disposal;
      state.disposing = true;
      downloadListeners.clear();
      const instances = [...new Set([...actorIdByInstance.keys(), ...closedInstances.pendingInstances()])];
      const retirements = instances.map(instanceId => handle.destroyApp(instanceId));
      state.disposal = Promise.allSettled([...retirements, retireRequestActor()]).then((results) => {
        const request = results.pop()!;
        const failures = results.filter((result): result is PromiseRejectedResult => result.status === "rejected");
        const retryable = results.every((result, index) => result.status === "fulfilled" || closedInstances.actorFor(instances[index]!) !== undefined);
        if (request.status === "rejected") failures.push(request);
        if (failures.length) {
          if (retryable) state.disposal = null;
          throw new PluginHandleRetirementError(failures.map(result => result.reason), retryable, "wgpu-plugin-handle.retirement-failed");
        }
        turnOutcomes.complete();
      });
      return state.disposal;
    },
  };
  return { handle };
}
