/** ⚡️ `applyHostEffects` and the effects that keep the refresh lane and the shell route in step with host effects.
 *
 * 🧱️ Child hook module of {@link ../🟦️.tsx | ShellHost}: `useApplyHostEffects` runs the original statements in order and returns the bindings later hooks and the render read; the parent merges them into the shared core object.
 */

import { captureFilePreviewWindowV1 } from "../⌨️window-scope/mount.ts";
import { showPendingMeshV1 } from "../../🛠️ShellHelpers/🧊️pending-mesh/🟦️.ts";
import { noteImportEffectV1 } from "./📥️document-load-effects/🛬️import-outcome/🟦️.ts";
import { serviceRefusalTextV1 } from "../🛫️spawned-session/🟢️request-service-operation/🗣️refusal/🟦️.ts";
import { startedTypedOperationV1 } from "../🏁️operation-settle/🟦️.ts";
import { agentReplacementExpiredTextV1, agentReplacementHeldTextV1, openAgentWorkV1, noteShellOperationCauseV1, refusesAgentReplacementV1 } from "../🚧️agent-replacement-guard/🟦️";
import { shellDialogOriginIsCurrentV1, shellDialogSessionIsCurrentV1, shellOwnerAfterFirstMountV1 } from "../🗨️dialog-origin/🟦️.ts";
import { useCallback, useEffect, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { applyOnDemandRequestEffect } from "./🧭️on-demand-request/🟦️.ts";
import { applyArtifactRequestEffect, sweepArtifactWatchesV1 } from "./🗿️artifact-request-effect/🟦️.ts";
import type { ShellPublicationV1 } from "../🛫️spawned-session/🟢️request-service-operation/publication.ts";
import { createShellArtifactBridgeV1 } from "./🗿️artifact-request-effect/🌉️bridge/🟦️.ts";
import { ARTIFACT_REQUEST_TOPIC_V1 } from "../../../../../🔌️plugin/🗿️artifact-access/🟦️.ts";
import { type Effect, resolveUiDirtyScope, SET_ACTIVE_TOOL_ACTION_ID, type UiDirtyScope, windowViewContext } from "@semio-tech/framework";
import { encodeEffectActionInvocation, type EffectInvocationSink } from "../../🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts";
import { logUnlessRetiredV1 } from "../🧱️built-node-stores/🟦️.ts";
import { causalOrderKeyV1 } from "../🎯️input-ledger/🟦️.ts";
// #region 🔌️Adapters
import { registerLinkedArtifactSource } from "../../🔌️PluginRuntime/🛰️runtime-singletons/linked-read-effect.ts";
import { guestBlobStore } from "../../🔌️PluginRuntime/🛰️runtime-singletons/guest-blob-effect.ts";
import { awaitDemandInstallV1 } from "../🚀️plugin-lifecycle/⏳️on-demand-activation/🔀️install/🟦️.ts";
import { createLinkedArtifactSourceV1 } from "../🔗️linked-artifact-source/🟦️.ts";
import { EXTERNAL_LINK_NOTICES_V1, openExternalLinkV1 } from "../../../../../../../../🔨️modules/🖱️ui/🖥️host/🔗️external-link/🟦️.ts";
import {
  LOCAL_CATALOG_ACTIONS_V1,
  localCatalogAdmissionV1,
  localCatalogAdmitMutationV1,
  localCatalogDocumentIdV1,
  localCatalogNoticeCodeV1,
  localCatalogNoticeTextV1,
  localCatalogRehydrationArgumentsV1
} from "../🗂️local-catalog/🟦️.ts";
import { type ActiveSession } from "../../🐚️Shell/📦️program-sessions/🟦️.ts";
import {
  downloadMediaExportBytes,
  downloadDataUrl,
  downloadMediaExport,
  mediaExportEncodingText,
  shellSegmentedDownloadSinkFactory,
  requestFileOpen
} from "../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import {
  typedOperationCompletionRefreshV1,
  hostEffectRefreshScopeV1,
  hostEffectsRewriteGuestRenderInputsV1
} from "../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import {
  operationProgressPartsV1,
  type OperationProgressV1,
  programHistoryProjectionsWithLoadV1
} from "../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import {
  importOpenedFilesV1,
  requestMediaFramesSourceV1,
  runMediaFramesV1,
  scheduleDispatchAction
} from "../../🛠️ShellHelpers/🎞️media-import/🟦️.ts";
import { parsePanelState } from "../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import { clipboardWriteFragmentFromEffect, writeSystemClipboardText } from "../../🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";
import { mediaClipboardNoticeCodeV1, mediaClipboardNoticeTextV1 } from "../../🛠️ShellHelpers/🖼️media-clipboard/🟦️.ts";
// #endregion 🔌️Adapters
import {
  captureSpaceArtifactCreationCatalogAuthorityV1,
  directoryCommandFromAction,
  mintDirectoryCommandRequestId,
  SPACE_INDEX_DOCUMENT_ID,
  type SpaceArtifactCreationOwnerV1,
  spaceArtifactCreationRequestFromAction,
  spaceIndexOpeningArgsV1
} from "../🧾️space-artifact-creation/🟦️.ts";
import type { ShellCoreAfterSpawnedSession } from "../🛫️spawned-session/🟦️.ts";
import { droppedPassIsPersonsV1, leftByChoiceV1, reportDroppedHostEffectsV1 } from "../📣️dropped-host-effects/🟦️.ts";
import { applyOpenWindowEffect } from "./🪟️open-window-effect/🟦️.ts";
import { applyOpenDialogEffect, applySetActiveToolEffect, applySetActiveUtilityEffect, applySpawnedPanelV1, effectProgramV1, toolNotificationWindowV1, notifyProgramToolChange } from "./🎛️view-state-effects/🟦️.ts";
import { applyLoadDocumentEffect, applyRequestFileOpenEffect } from "./📥️document-load-effects/🟦️.ts";
import { SelectedFileRegistryV1 } from "./🎟️selected-file-operations/🟦️.ts";
import type { OpenDocumentSession } from "../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";
import { documentSwitchTextV1 } from "../🔀️document-switch/🟦️.ts";
import { shellReportNoticeV1 } from "../🍞️transient-notice/🟦️.tsx";
import { applyDownloadMediaExportEffect, retiredDownloadV1, applyIconRenderExportEffect, applyVideoRenderExportEffect } from "./📤️export-effects/🟦️.ts";
import { applyDispatchActionEffect, applyInvokeExtensionEffect, applyRequestMediaFramesEffect } from "./🔁️dispatch-media-and-extension-effects/🟦️.ts";
import { applyReplayShellCommandEffect } from "./🎯️replay-shell-command-effect/🟦️.ts";
import { DOCUMENT_RESTORED_ACTION_ID } from "../../🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
import { applyOpenPluginInstanceEffect, applySpawnPluginInstanceEffect } from "./🌱️spawn-and-open-instance-effects/🟦️.ts";
import { useOperationCompletionSubscriptions, useOperationProgressSubscriptions } from "./📡️operation-subscriptions/🟦️.ts";

export type ShellCoreAfterApplyHostEffects = ShellCoreAfterSpawnedSession & ReturnType<typeof useApplyHostEffects>;

//#region FrameworkOsShell
export function useApplyHostEffects(core: ShellCoreAfterSpawnedSession) {
  const {
    catalog, hostMode, dispatch, historyStore, loadedPlugins,
    session, applyHistoryPatch, leftoverReplaceRefreshBodiesV1, applyLeftoverInteractionView, refreshHistorySnapshot,
    spacePrograms, clipboardFragmentRef, settleOperation, sessionWorkRef, sealedInstancesRef,
    dropForSealedInstance, dropForRetiredInstance, openSpaceIdRef, openInstanceIdRef, sessionRef, identityRef,
    uiLocaleRef, uiTerminologyRef, showTransientNoticeRef, replayShellOwnedCommandRef, openDocumentRef,
    openResolvedArtifactRef, resolveArtifactOpeningWithActivationRef, spaceArtifactCreationOwnersRef,
    setSpaceArtifactCreationUi, spaceArtifactCreationCatalogRef, spaceArtifactCreationCatalogUiRef,
    setSpaceAdministration, spaceAdministrationRef, spaceAdministrationEpochRef, localDataDir, localCatalogRef,
    rehydratedLocalDocumentsRef, segmentedDownloadAbortRef, openDocumentSessionsRef, loadDocumentPair,
    captureDialogOrigin, captureEffectOwner, isCurrentEffectOwner, captureProgramEffectOwner, makeOwnedDialog,
    spaceDirectoryHistoriesRef, adoptSharedSpaceAccess, loadedPluginsRef, ensureBackboneWorker, writeLocalDocumentRef,
    recordLocalCatalogRef, navigateShellUri, spawnedAppsRef, spawnedRosterKey, writeUtilityRegister,
    writeToolRegister, activeWindowIdRef, shellStateRef, resolvedTargetViewState,
    applyHostEffectsRef, refreshUi, refreshSpawnedUi, ensureSpawnedPlugin, requestServiceOperation, hostPorts
  } = core;
  const installPluginRef = useRef(core.installPlugin);
  installPluginRef.current = core.installPlugin;
  const [artifactAccess] = useState(() => hostPorts?.artifactAccess?.(createShellArtifactBridgeV1({ documents: core.documents, loadedPluginsRef, sessionRef, spawnedAppsRef, openDocumentSessionsRef, historyStore, applyHistoryPatch, applyHostEffectsRef, captureProgramEffectOwner, localCatalogRef: core.localCatalogRef, localDataDir: core.localDataDir, readLocalDocumentRef: core.readLocalDocumentRef, writeLocalDocumentRef: core.writeLocalDocumentRef, recordLocalCatalogRef: core.recordLocalCatalogRef, openDocumentRef: core.openDocumentRef, closeDocumentRef: core.closeDocumentRef, documentAttachmentLane: core.documentAttachmentLane, catalog: core.catalog, installPlugin: (pluginId, rebuiltAt, signal) => installPluginRef.current(pluginId, rebuiltAt, signal), pluginOpInFlightRef: core.pluginOpInFlightRef, refreshUiRef: core.refreshUiRef, uiTerminologyRef, uiLocaleRef, identityRef, sharedSpaceAccessRef: core.sharedSpaceAccessRef })));
  useEffect(() => registerLinkedArtifactSource(createLinkedArtifactSourceV1({
    openPrograms: () => {
      const primary = sessionRef.current;
      return [
        ...[...openDocumentSessionsRef.current.values()].map((entry) => ({ pluginId: entry.plugin.pluginId, appId: entry.session.app.id, instanceId: entry.session.instanceId, documentId: entry.documentId })),
        ...(primary ? [{ pluginId: primary.pluginId, appId: primary.app.id, instanceId: primary.instanceId }] : []),
        ...spawnedAppsRef.current,
      ];
    },
    plugin: (pluginId) => {
      const loaded = loadedPluginsRef.current.find((entry) => entry.handle.pluginId === pluginId);
      return loaded && { handle: loaded.handle, apps: loaded.manifest.apps };
    },
    loadPlugin: (pluginId, signal) => awaitDemandInstallV1(() => installPluginRef.current(pluginId), (waiting) => core.pluginOpInFlightRef.current.waitForRelease(pluginId, waiting), signal).then(() => {}),
    keptDocument: (documentId) => localCatalogRef.current.documents.find((entry) => entry.documentId === documentId),
    readKept: (document) => core.readLocalDocumentRef.current(document),
    drain: (handle, instanceId) => core.documentAttachmentLane(handle as Parameters<typeof core.documentAttachmentLane>[0], instanceId).drain(),
    blob: (hash) => guestBlobStore().get(hash),
  })), []);
  const [selectedFileOperations] = useState(() => new SelectedFileRegistryV1<OpenDocumentSession["plugin"], OpenDocumentSession>());
  const applyHostEffects = useCallback(
    async (effects: readonly Effect[], baseSession: ActiveSession, uiScope: UiDirtyScope | undefined, effectOwner: ReturnType<typeof captureEffectOwner>, windowViewInputBody?: string, observe?: (publication: ShellPublicationV1) => void) => {
      const followUpOwner = () => shellOwnerAfterFirstMountV1(effectOwner, captureProgramEffectOwner(baseSession));
      const passOwner = effects.length > 0 && effects.every((effect) => typeof effect === "object" && "dispatchAction" in effect) ? followUpOwner() : effectOwner;
      const reportDropped = (lost: readonly Effect[]) => reportDroppedHostEffectsV1(lost.filter((effect) => effect !== "requestSync"), droppedPassIsPersonsV1(core.inputLedgerRef.current.recent(), effectOwner.inputSeq), uiLocaleRef.current, (text, kind, code) => showTransientNoticeRef.current(text, kind, code), leftByChoiceV1(effectOwner.choicesMade, core.documents.documentSwitchesV1.choiceMark()));
      const effectOrigin = effectOwner.presentation;
      if (effects.length === 0 && sealedInstancesRef.current.sealed(effectOwner.plugin, baseSession.pluginId, baseSession.instanceId)) return;
      if (dropForSealedInstance(effectOwner.plugin, baseSession, "host effects", `${effects.length} effect(s)`)) return;
      if (refusesAgentReplacementV1(baseSession.pluginId, baseSession.instanceId, effectOwner.inputSeq, undefined, effects, () => showTransientNoticeRef.current(agentReplacementExpiredTextV1(uiLocaleRef.current), "warning"))) {
        showTransientNoticeRef.current(agentReplacementHeldTextV1(uiLocaleRef.current), "warning");
        return;
      }
      const applyResponseAs = (owner: ReturnType<typeof captureEffectOwner>): EffectInvocationSink => async (response, target) => {
        applyHistoryPatch(response.historyPatch, false, { pluginId: target.pluginId, instanceId: target.instanceId });
        applyLeftoverInteractionView(response.output, undefined, target);
        const started = startedTypedOperationV1(response.output);
        if (started) noteShellOperationCauseV1(target.pluginId, target.instanceId, started.operation, owner.inputSeq);
        await applyHostEffects(response.requestedEffects ?? [], target, resolveUiDirtyScope(response.uiScope), owner);
      };
      const applyDeferredResponse = applyResponseAs(effectOwner);
      let nextViewState = baseSession.viewState;
      let provable = effects.every((effect) => effect === "requestSync" || "notify" in effect || "downloadMediaExport" in effect || "loadDocument" in effect || ("replayShellCommand" in effect && effect.replayShellCommand.actionId === DOCUMENT_RESTORED_ACTION_ID));
      const published = () => { if (provable && isCurrentEffectOwner(effectOwner)) observe?.("applied"); };
      const notices: string[] = [];
      const announce = (kind: "info" | "warning") => showTransientNoticeRef.current(notices.join(" "), kind);
      for (const [index, effect] of effects.entries()) {
        if (!isCurrentEffectOwner(passOwner)) { reportDropped(effects.slice(index)); return; }
        if (effect === "requestSync") continue;
        if ("publishEvent" in effect && effectOwner.plugin && noteImportEffectV1(effectOwner.plugin, baseSession.instanceId, effect)) continue;
        if ("notify" in effect) {
          if (effectOwner.plugin) noteImportEffectV1(effectOwner.plugin, baseSession.instanceId, effect);
          const report = shellReportNoticeV1(effect.notify.message, uiLocaleRef.current);
          if (report !== null) showTransientNoticeRef.current(report.message, "warning", "shell.report", undefined, report.details);
          else if (effect.notify.message) {
            notices.push(effect.notify.message);
            announce("warning");
          }
          continue;
        }
        if ("clipboardWrite" in effect) {
          clipboardFragmentRef.current = clipboardWriteFragmentFromEffect(effect);
          void writeSystemClipboardText(clipboardFragmentRef.current, (notice) => showTransientNoticeRef.current(mediaClipboardNoticeTextV1(notice, uiLocaleRef.current), "warning", mediaClipboardNoticeCodeV1(notice)), () => isCurrentEffectOwner(passOwner));
          continue;
        }
        if ("setPanel" in effect) {
          nextViewState = { ...nextViewState, panelJson: effect.setPanel.panelJson };
          continue;
        }
        if ("setActiveUtility" in effect) {
          const emitter = effectProgramV1(core, baseSession);
          if (emitter) nextViewState = applySetActiveUtilityEffect({ program: emitter, writeUtilityRegister, activeWindowIdRef, effect, nextViewState, answeredSeq: effectOwner.inputSeq });
          continue;
        }
        if ("setActiveTool" in effect) {
          const toolId = effect.setActiveTool.toolId;
          const emitter = effectProgramV1(core, baseSession);
          if (!emitter) continue;
          const applied = applySetActiveToolEffect({ program: emitter, writeToolRegister, effect, nextViewState, answeredSeq: effectOwner.inputSeq });
          nextViewState = applied.viewState;
          if (!applied.changed) continue;
          const program = loadedPlugins.find((entry) => entry.handle.pluginId === baseSession.pluginId)?.handle;
          if (!program) continue;
          const resolved = { ...resolvedTargetViewState(baseSession), activeToolId: toolId || undefined };
          const windowId = toolNotificationWindowV1(baseSession.viewState.windowId, resolvedTargetViewState(baseSession, true).windowId, resolved.windowInstances);
          const target = { ...baseSession, viewState: (windowId ? windowViewContext(resolved, windowId) : undefined) ?? resolved };
          await notifyProgramToolChange({
            windowId,
            toolId,
            current: () => isCurrentEffectOwner(effectOwner),
            notify: () => program.handleAction(baseSession.instanceId, encodeEffectActionInvocation(target, SET_ACTIVE_TOOL_ACTION_ID, { toolId }), target.viewState, effectOwner.inputSeq === null ? undefined : { order: causalOrderKeyV1({ inputSeq: effectOwner.inputSeq, causedBy: effectOwner.inputSeq }) }),
            apply: (response) => applyDeferredResponse(response, target),
          }).catch(logUnlessRetiredV1("[os-shell] program tool notification failed"));
          continue;
        }
        if ("openWindow" in effect) {
          applyOpenWindowEffect({ core, effect, baseSession, applyDeferredResponse, effectOwner });
          continue;
        }
        if ("openDialog" in effect) {
          applyOpenDialogEffect({ shellStateRef, spawnedAppsRef, makeOwnedDialog, dispatch, effect, baseSession, effectOwner: passOwner });
          continue;
        }
        if ("publishEvent" in effect && effect.publishEvent.topic === ARTIFACT_REQUEST_TOPIC_V1) {
          applyArtifactRequestEffect({ loadedPluginsRef, sessionRef, spawnedAppsRef, isCurrentEffectOwner, captureProgramEffectOwner, resolvedTargetViewState, catalog, port: artifactAccess, effect, baseSession, applyResponseAs, effectOwner });
          continue;
        }
        if ("publishEvent" in effect && applyOnDemandRequestEffect(effect)) continue;
        if ("navigate" in effect) {
          navigateShellUri(effect.navigate.uri);
          continue;
        }
        if ("loadDocument" in effect) {
          const origin = effect.operationOrigin;
          const operation = origin === undefined ? undefined : { instanceId: origin.receiver, operation: origin.operation, generation: origin.generation };
          const loaded = await applyLoadDocumentEffect({ loadedPlugins, uiTerminologyRef, uiLocaleRef, historyStore, loadDocumentPair, isCurrentEffectOwner, refreshHistorySnapshot, baseSession, effect, core, effectOwner, selectedFileOperations, ...(operation === undefined ? {} : { operation }) });
          if (!loaded) { provable = false; break; }
          continue;
        }
        if ("openExternalUrl" in effect) {
          if (!openExternalLinkV1(effect.openExternalUrl.url)) showTransientNoticeRef.current(EXTERNAL_LINK_NOTICES_V1.refused[uiLocaleRef.current], "warning");
          continue;
        }
        if ("downloadMediaExport" in effect) {
          try {
            const exported = await applyDownloadMediaExportEffect({ segmentedDownloadAbortRef, isCurrentEffectOwner, documentTransferRef: core.documentTransferRef, scope: core.scope, effect, baseSession, effectOwner, uiLocaleRef, showTransientNoticeRef });
            if (exported !== null) {
              const kind = notices.length > 0 ? "warning" : "info";
              notices.unshift(exported);
              announce(kind);
            }
          } catch (error) {
            if (retiredDownloadV1(error)) showTransientNoticeRef.current(documentSwitchTextV1(uiLocaleRef.current, "exportInterrupted"), "error", "document.export-interrupted");
            throw error;
          }
          continue;
        }
        if ("videoRenderExport" in effect) {
          applyVideoRenderExportEffect({ catalog, uiLocaleRef, showTransientNoticeRef, effect, baseSession });
          continue;
        }
        if ("iconRenderExport" in effect) {
          void applyIconRenderExportEffect({ effect, baseSession, notices, uiLocaleRef, showTransientNoticeRef, openWithPrompts: core.openWithPrompts, current: () => isCurrentEffectOwner(passOwner) });
          continue;
        }
        if ("requestFileOpen" in effect) {
          const answered = openAgentWorkV1(effectOwner.inputSeq);
          const inputWindow = effectOwner.inputSeq === null ? undefined : core.inputLedgerRef.current.entry(effectOwner.inputSeq)?.provenance.windowId ?? null;
          const previewWindow = captureFilePreviewWindowV1(core.mountedWindowOwnersRef, inputWindow, activeWindowIdRef.current);
          dispatch({ type: "SET_MOBILE_PANEL_VISIBLE", value: false });
          try {
            await applyRequestFileOpenEffect({
              showPendingMesh: previewWindow ? (owner, file) => previewWindow.retain(() => showPendingMeshV1(owner, file)) : undefined,
              originWindow: previewWindow?.id ?? null,
              uiTerminologyRef, showTransientNoticeRef, loadedPlugins, isCurrentEffectOwner, resolvedTargetViewState,
              effect, baseSession, core, applyDeferredResponse, effectOwner, selectedFileOperations,
            });
          } finally {
            answered();
          }
          continue;
        }
        if ("dispatchAction" in effect) {
          applyDispatchActionEffect({
            loadedPluginsRef, sessionWorkRef: core.sessionWorkRef, awaitOperationSettle: core.awaitOperationSettle, documentLoadGateRef: core.documentLoadGateRef, isCurrentEffectOwner: () => isCurrentEffectOwner(followUpOwner()), resolvedTargetViewState, effect, baseSession, effectOwner,
            applyDeferredResponse: (response, target) => applyResponseAs(followUpOwner())(response, target),
          });
          continue;
        }
        if ("requestServiceOperation" in effect) {
          await requestServiceOperation(baseSession, effect.requestServiceOperation, () => isCurrentEffectOwner(effectOwner)).catch((error: unknown) => {
            const told = serviceRefusalTextV1(error, uiLocaleRef.current);
            if (told === null) throw error;
            if (isCurrentEffectOwner(effectOwner)) showTransientNoticeRef.current(told, "info", error instanceof Error ? error.message : "installed-service.unavailable");
          });
          continue;
        }
        if ("replayShellCommand" in effect) {
          await applyReplayShellCommandEffect({ showTransientNoticeRef, uiLocaleRef, spaceAdministrationEpochRef, identityRef, ensureBackboneWorker, spaceAdministrationRef, setSpaceAdministration, openDocumentSessionsRef, shellStateRef, spaceArtifactCreationCatalogRef, spaceArtifactCreationCatalogUiRef, spaceArtifactCreationOwnersRef, setSpaceArtifactCreationUi, spaceDirectoryHistoriesRef, hostPorts, adoptSharedSpaceAccess, resolveArtifactOpeningWithActivationRef, openResolvedArtifactRef, isCurrentEffectOwner, openDocumentRef, localDataDir, writeLocalDocumentRef, recordLocalCatalogRef, loadedPluginsRef, resolvedTargetViewState, rehydratedLocalDocumentsRef, localCatalogRef, replayShellOwnedCommandRef, effect, baseSession, effectOrigin, effectOwner, applyDeferredResponse, core });
          continue;
        }
        if ("requestMediaFrames" in effect) {
          await applyRequestMediaFramesEffect({ loadedPlugins, isCurrentEffectOwner, resolvedTargetViewState, effect, baseSession, core, applyDeferredResponse, effectOwner });
          continue;
        }
        if ("invokeExtension" in effect) {
          applyInvokeExtensionEffect({ loadedPluginsRef, sessionRef, sessionWorkRef, dropForSealedInstance, isCurrentEffectOwner, sealedInstancesRef, baseSession, effect, effectOwner, applyDeferredResponse });
          continue;
        }
        if ("spawnPluginInstance" in effect) {
          const nextViewStateNext = await applySpawnPluginInstanceEffect({ spacePrograms, ensureSpawnedPlugin, isCurrentEffectOwner, effect, effectOwner, nextViewState });
          if (nextViewStateNext === null) return;
          nextViewState = nextViewStateNext;
          continue;
        }
        if ("openPluginInstance" in effect) {
          const nextViewStateNext = await applyOpenPluginInstanceEffect({ spacePrograms, ensureSpawnedPlugin, isCurrentEffectOwner, openSpaceIdRef, openInstanceIdRef, navigateShellUri, effect, effectOwner, nextViewState });
          if (nextViewStateNext === null) return;
          nextViewState = nextViewStateNext;
          continue;
        }
      }
      const nextSession = { ...baseSession, viewState: nextViewState };
      if (!isCurrentEffectOwner(passOwner)) { reportDropped(nextViewState === baseSession.viewState ? [] : effects); return; }
      const contributor = [...core.contributorInstancesRef.current.values()].find(entry => entry.pluginId === baseSession.pluginId && entry.instanceId === baseSession.instanceId);
      if (contributor) {
        contributor.viewState = nextViewState;
        const primary = sessionRef.current;
        if (!primary) return;
        if (contributor.ownerId.startsWith(`${primary.pluginId}:${primary.instanceId}:`)) await refreshUi(primary, { kind: "full" }, undefined, true);
        else {
          const parent = spawnedAppsRef.current.find(entry => contributor.ownerId.startsWith(`${entry.pluginId}:${entry.instanceId}:`));
          if (parent) await refreshSpawnedUi(parent, primary.viewState, { kind: "full" });
        }
        published();
        return;
      }
      const viewStateRewrittenByEffects = nextViewState !== baseSession.viewState;
      const isSpawnedPluginSession = hostMode && !shellDialogSessionIsCurrentV1(baseSession, shellStateRef.current.pluginRuntime.session);
      dispatch({
        type: "SET_SESSION",
        value: (current) => {
          if (!isCurrentEffectOwner(effectOwner) || !shellDialogOriginIsCurrentV1(effectOrigin, captureDialogOrigin(current))) return current;
          if (!current) return current;
          if (isSpawnedPluginSession) return { ...current, viewState: applySpawnedPanelV1(current.viewState, baseSession.viewState, nextViewState) };
          if (!shellDialogSessionIsCurrentV1(current, nextSession)) return current;
          return viewStateRewrittenByEffects ? { ...current, viewState: nextViewState } : current;
        },
      });
      const refreshScope = hostEffectRefreshScopeV1(effects, uiScope ?? { kind: "full" }, nextSession.app.windowKinds.map((kind) => kind.bodyKey), windowViewInputBody);
      if (effectOwner.browserActor !== undefined) {
        if (refreshScope.kind === "none" || isCurrentEffectOwner(effectOwner) && effectOwner.browserActor.refresh(nextSession)) published();
        return;
      }
      if (isSpawnedPluginSession) {
        const spawned = parsePanelState(nextViewState)?.spawnedApps.find((entry) => entry.pluginId === baseSession.pluginId && entry.instanceId === baseSession.instanceId);
        if (spawned) await refreshSpawnedUi(spawned, nextViewState, refreshScope);
      } else if (shellDialogSessionIsCurrentV1(shellStateRef.current.pluginRuntime.session, nextSession)) {
        const windowViewInputChanged = windowViewInputBody !== undefined;
        await refreshUi(nextSession, refreshScope, undefined, windowViewInputChanged || leftoverReplaceRefreshBodiesV1(), windowViewInputChanged || hostEffectsRewriteGuestRenderInputsV1(effects) || nextViewState !== baseSession.viewState);
      }
      published();
    },
    [applyHistoryPatch, applyLeftoverInteractionView, catalog,captureDialogOrigin, captureEffectOwner, dropForSealedInstance, isCurrentEffectOwner, loadDocumentPair, makeOwnedDialog, refreshHistorySnapshot, ensureSpawnedPlugin, loadedPlugins, navigateShellUri, refreshSpawnedUi, refreshUi, requestServiceOperation, resolvedTargetViewState, selectedFileOperations, session, writeUtilityRegister, writeToolRegister, spacePrograms, hostMode, hostPorts?.documentAccess, hostPorts?.artifactAccess],
  );
  core.applyHostEffects = applyHostEffects;
  applyHostEffectsRef.current = applyHostEffects;
  useEffect(() => sweepArtifactWatchesV1({ loadedPluginsRef, sessionRef, spawnedAppsRef }), [session?.pluginId, session?.instanceId, spawnedRosterKey]);

  const contributorInstancesRef = core.contributorInstancesRef;
  const contributorRosterKey = JSON.stringify([...contributorInstancesRef.current].map(([key, entry]) => [key, entry.pluginId, entry.instanceId, entry.ownerId]));
  useOperationCompletionSubscriptions({ spawnedWorkspacesRef: core.spawnedWorkspacesRef, session, loadedPluginsRef, settleOperation, applyHistoryPatch, captureProgramEffectOwner, applyLeftoverInteractionView, dropForRetiredInstance, isCurrentEffectOwner, hostMode, spawnedAppsRef, spawnedRosterKey, contributorInstancesRef, contributorRosterKey, showTransientNoticeRef, uiTerminologyRef, applyHostEffects });

  useOperationProgressSubscriptions({ spawnedWorkspacesRef: core.spawnedWorkspacesRef, session, loadedPluginsRef, applyHistoryPatch, captureProgramEffectOwner, dropForRetiredInstance, isCurrentEffectOwner, hostMode, spawnedAppsRef, spawnedRosterKey, contributorInstancesRef, contributorRosterKey, applyHostEffects });

  return {};
}
//#endregion FrameworkOsShell
