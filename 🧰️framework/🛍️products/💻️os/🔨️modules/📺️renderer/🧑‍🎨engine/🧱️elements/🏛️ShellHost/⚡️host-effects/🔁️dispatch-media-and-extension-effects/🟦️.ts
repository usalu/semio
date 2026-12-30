/** 🔁️ The host effects that continue program work: re-dispatch, media frame requests and extension invocation.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | useApplyHostEffects}: each function is one effect arm of the `applyHostEffects` pass, moved verbatim. */
import { SemioFaultError, resolveWindowActions, type Effect } from "@semio-tech/framework";
import { documentLoadCancelledV1 } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { DOCUMENT_LOADING_CODE_V1, dispatchAfterDocumentLoadV1 } from "../../⏳️document-load-gate/🟦️.ts";
import { runFollowUpUntilSettledV1, startedTypedOperationV1 } from "../../🏁️operation-settle/🟦️.ts";
import { TIME_TRAVEL_VERBS } from "../../../🛠️ShellHelpers/⏪️time-travel/🟦️.tsx";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { makeEffectDispatchOne, ownedEffectInvocationV1, type EffectInvocationSink } from "../../../🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts";
import { declaredProgramCommandV1 } from "../../📨️program-invocation/🟦️.ts";
import { attachmentHoldingV1 } from "../../🫸️first-save/🟦️.ts";
import { mediaImportNoticeSeverityV1, mediaImportNoticeTextV1, requestMediaFramesSourceV1, runMediaFramesV1, scheduleDispatchAction, type MediaImportNoticeV1 } from "../../../🛠️ShellHelpers/🎞️media-import/🟦️.ts";
import { parsePanelState } from "../../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import { isPluginInstanceRetiredV1 } from "../../../🔌️PluginRuntime/🟦️.tsx";
import { dispatchInvokeExtensionEffect } from "../../🔌️extension-runtime/🟦️.ts";
import type { ShellCoreAfterSpawnedSession } from "../../🛫️spawned-session/🟦️.ts";
import { TOOL_RUN_START_ACTION_ID } from "@semio-tech/framework/tool-run";
import { toolRunStartWindowV1, toolRunWindowsOfV1 } from "../../../🛠️ShellHelpers/⏯️tool-run-window/🟦️.ts";

/** 🔂️ Schedules the program's self re-dispatch through the host continuation scheduler. */
export function applyDispatchActionEffect({ loadedPluginsRef, sessionWorkRef, awaitOperationSettle, documentLoadGateRef, isCurrentEffectOwner, resolvedTargetViewState, effect, baseSession, applyDeferredResponse, effectOwner }: Pick<ShellCoreAfterSpawnedSession, "loadedPluginsRef" | "sessionWorkRef" | "awaitOperationSettle" | "documentLoadGateRef" | "isCurrentEffectOwner" | "resolvedTargetViewState"> & {
  readonly effect: Extract<Effect, Readonly<Record<"dispatchAction", unknown>>>;
  readonly baseSession: ActiveSession;
  readonly applyDeferredResponse: EffectInvocationSink;
  readonly effectOwner: ReturnType<ShellCoreAfterSpawnedSession["captureEffectOwner"]>;
}) {
  const { action: dispatchActionId, args: dispatchArgs, delayMs } = effect.dispatchAction;
  const pluginEntry = loadedPluginsRef.current.find((entry) => entry.handle.pluginId === baseSession.pluginId);
  if (!pluginEntry) {
    console.error(`[os-shell] dispatchAction "${dispatchActionId}" dropped: no loaded program for "${baseSession.pluginId}" (loaded: ${loadedPluginsRef.current.map((entry) => entry.handle.pluginId).join(", ") || "none"})`);
    return;
  }
  const current = () => isCurrentEffectOwner(effectOwner);
  let started: bigint | undefined;
  const dispatchOnce = makeEffectDispatchOne(pluginEntry, baseSession, async (response, target) => {
    started = startedTypedOperationV1(response.output)?.operation;
    await applyDeferredResponse(response, target);
  }, current, resolvedTargetViewState, { causedBy: effectOwner.inputSeq, windowId: baseSession.viewState.windowId ?? null });
  const { pluginId, instanceId } = baseSession;
  const dispatch = (action: string, args?: Record<string, unknown>) => runFollowUpUntilSettledV1(() => sessionWorkRef.current.begin(pluginId, instanceId, "typed-operation"), async () => {
    started = undefined;
    await dispatchOnce(action, args);
    return started;
  }, (operation) => awaitOperationSettle(pluginEntry.handle, instanceId, operation));
  const toolRunStartArgs = (args: Record<string, unknown> | undefined) => {
    const view = resolvedTargetViewState(baseSession);
    const named = typeof args?.windowId === "string" ? args.windowId : undefined;
    const requested = named ?? view.windowId ?? view.focusedWindowId;
    const windowId = toolRunStartWindowV1({
      app: baseSession.app,
      toolId: args?.toolId,
      activeToolId: view.activeToolId,
      activeUtilityId: requested === undefined ? undefined : view.activeUtilityByWindowId?.[requested],
      windows: view.windowInstances ?? [],
      requested,
      held: toolRunWindowsOfV1(pluginEntry.handle, baseSession.instanceId),
      chosen: named !== undefined,
    });
    if (windowId === null) return null;
    return windowId === undefined ? args : { ...args, windowId };
  };
  scheduleDispatchAction(dispatchActionId, dispatchArgs as Record<string, unknown> | undefined, delayMs, async (action, requestedArgs) => {
    await attachmentHoldingV1(baseSession.pluginId, baseSession.instanceId, "view", false);
    if (!current()) return;
    const args = action === TOOL_RUN_START_ACTION_ID ? toolRunStartArgs(requestedArgs) : requestedArgs;
    if (args === null) return;
    const gate = documentLoadGateRef.current;
    if (gate.loading(baseSession.pluginId, baseSession.instanceId)) {
      if (action === TIME_TRAVEL_VERBS.cancelReplay) return dispatch(action, args);
      const { app } = baseSession;
      const { address } = ownedEffectInvocationV1({ ...baseSession, viewState: resolvedTargetViewState(baseSession) }, action, args);
      const windowKind = "windowKindId" in address ? app.windowKinds.find(window => window.id === address.windowKindId) : undefined;
      const kind = windowKind === undefined
        ? "owner" in address ? declaredProgramCommandV1({ commandAddress: address as Parameters<typeof declaredProgramCommandV1>[0]["commandAddress"] }, { pluginId: baseSession.pluginId, app })?.kind : undefined
        : resolveWindowActions(app, windowKind).find(entry => entry.id === action)?.kind;
      if (kind === "view" || kind === "interaction") return dispatch(action, args);
    }
    await dispatchAfterDocumentLoadV1(gate, baseSession.pluginId, baseSession.instanceId, current, () => dispatch(action, args),
      error => error instanceof SemioFaultError && error.fault.origin === "framework" && error.fault.retryable === true && error.fault.code === DOCUMENT_LOADING_CODE_V1);
  });
}

/** 🎥️ Answers a media frame request through the program's media transport. */
export async function applyRequestMediaFramesEffect({ loadedPlugins, isCurrentEffectOwner, resolvedTargetViewState, effect, baseSession, core, applyDeferredResponse, effectOwner }: Pick<ShellCoreAfterSpawnedSession, "loadedPlugins" | "isCurrentEffectOwner" | "resolvedTargetViewState"> & {
  readonly effect: Extract<Effect, Readonly<Record<"requestMediaFrames", unknown>>>;
  readonly baseSession: ActiveSession;
  readonly core: ShellCoreAfterSpawnedSession;
  readonly applyDeferredResponse: EffectInvocationSink;
  readonly effectOwner: ReturnType<ShellCoreAfterSpawnedSession["captureEffectOwner"]>;
}) {
  const { accept, payload, frameAction, doneAction, fallbackAction, sampleStride, maxFrames, maxLongEdgePx, fpsHint, args } = effect.requestMediaFrames;
  const pluginEntry = loadedPlugins.find((entry) => entry.handle.pluginId === baseSession.pluginId);
  const source = pluginEntry ? await requestMediaFramesSourceV1(accept, payload) : null;
  if (pluginEntry && source) {
    const task = core.documentTransferRef.current.trackDocumentTransfer(source.name, baseSession.pluginId);
    const notify = (notice: MediaImportNoticeV1) => core.showTransientNoticeRef.current(mediaImportNoticeTextV1(notice, core.uiLocaleRef.current), mediaImportNoticeSeverityV1(notice), `media-import.${notice.code}`);
    try {
      const current = () => isCurrentEffectOwner(effectOwner);
      const applyMediaResponse: EffectInvocationSink = async (response, target) => {
        await applyDeferredResponse(response, target);
        const started = startedTypedOperationV1(response.output);
        if (started === undefined) return;
        const completion = await core.awaitOperationSettle(pluginEntry.handle, target.instanceId, started.operation);
        if (completion?.fault) throw completion.fault;
        if (completion === null && current()) throw new Error("Media callback completion could not be confirmed");
      };
      const dispatchOne = makeEffectDispatchOne(pluginEntry, baseSession, applyMediaResponse, current, resolvedTargetViewState, { causedBy: effectOwner.inputSeq, windowId: baseSession.viewState.windowId ?? null });
      const outcome = await runMediaFramesV1({ frameAction, doneAction, fallbackAction, sampleStride: sampleStride ?? 0, maxFrames: maxFrames ?? 0, maxLongEdgePx: maxLongEdgePx ?? 0, fpsHint: fpsHint ?? 0, args: args as Record<string, unknown> | undefined }, source, dispatchOne, baseSession.app, task.signal, task.progress, undefined, notify);
      if (outcome === "cancelled") core.documentTransferRef.current.notifyDocumentTransfer("import-cancelled", source.name, "info");
    } catch (error) {
      if (documentLoadCancelledV1(error, task.signal)) {
        core.documentTransferRef.current.notifyDocumentTransfer("import-cancelled", source.name, "info");
        return;
      }
      console.error(`[os-shell] video import of "${source.name}" stopped`, error);
      notify({ code: "interrupted", file: source.name });
    } finally {
      task.finish();
    }
  }
}

/** 🧩️ Invokes an extension capability and feeds its completion back through the effect pass. */
export function applyInvokeExtensionEffect({ loadedPluginsRef, sessionRef, sessionWorkRef, dropForSealedInstance, isCurrentEffectOwner, sealedInstancesRef, baseSession, effect, effectOwner, applyDeferredResponse }: Pick<ShellCoreAfterSpawnedSession, "loadedPluginsRef" | "sessionRef" | "sessionWorkRef" | "dropForSealedInstance" | "isCurrentEffectOwner" | "sealedInstancesRef"> & {
  readonly baseSession: ActiveSession;
  readonly effect: Extract<Effect, Readonly<Record<"invokeExtension", unknown>>>;
  readonly effectOwner: ReturnType<ShellCoreAfterSpawnedSession["captureEffectOwner"]>;
  readonly applyDeferredResponse: EffectInvocationSink;
}) {
  const pluginsNow = loadedPluginsRef.current;
  const requesterId = pluginsNow.some((entry) => entry.handle.pluginId === baseSession.pluginId) ? baseSession.pluginId : sessionRef.current?.pluginId;
  const requester = requesterId && pluginsNow.some((entry) => entry.handle.pluginId === requesterId) ? { pluginId: requesterId, instanceId: baseSession.instanceId } : baseSession;
  const requesterHandle = pluginsNow.find(entry => entry.handle.pluginId === requester.pluginId)?.handle ?? null;
  const releaseExtensionWork = sessionWorkRef.current.begin(requester.pluginId, requester.instanceId, "extension-invocation");
  void dispatchInvokeExtensionEffect(pluginsNow, requester, effect.invokeExtension, async (requestingPlugin, response) => {
    if (dropForSealedInstance(requestingPlugin.handle, requester, "extension answer", effect.invokeExtension.extensionId)) throw new Error("extension.requester-retired");
    if (!isCurrentEffectOwner(effectOwner)) throw new Error("extension.requester-retired");
    const current = sessionRef.current;
    const handle = loadedPluginsRef.current.find((entry) => entry.handle.pluginId === requester.pluginId)?.handle;
    if (!current || handle !== requestingPlugin.handle) throw new Error("extension.requester-retired");
    const primary = current.pluginId === baseSession.pluginId && current.instanceId === baseSession.instanceId;
    const spawned = parsePanelState(current.viewState)?.spawnedApps.some((entry) => entry.pluginId === baseSession.pluginId && entry.instanceId === baseSession.instanceId);
    if (!primary && !spawned) throw new Error("extension.requester-retired");
    await applyDeferredResponse(response, primary ? current : { ...baseSession, viewState: current.viewState });
  }).catch((error) => {
    const { extensionId, capability, req } = effect.invokeExtension;
    if (sealedInstancesRef.current.sealed(requesterHandle, requester.pluginId, requester.instanceId)) return;
    if (isPluginInstanceRetiredV1(error)) return;
    console.error(`[os-shell] extension ${extensionId}.${capability} request ${req} failed after its dispatch`, error);
  }).finally(releaseExtensionWork);
}
