/** ⚡️ `applyHostEffects` and the effects that keep the refresh lane and the shell route in step with host effects.
 *
 * 🧱️ Child hook module of {@link ../🟦️.tsx | ShellHost}: `useApplyHostEffects` runs the original statements in order and returns the bindings later hooks and the render read; the parent merges them into the shared core object.
 */

import { startedTypedOperationV1 } from "../🏁️operation-settle/🟦️.ts";
import { agentReplacementHeldTextV1, noteShellOperationCauseV1, refusesAgentReplacementV1 } from "../🚧️agent-replacement-guard/🟦️";
import { shellDialogOriginIsCurrentV1, shellDialogSessionIsCurrentV1 } from "../🗨️dialog-origin/🟦️.ts";
import { useCallback, useState } from "../../⚛️react-port/🟦️.ts";
import { applyOnDemandRequestEffect } from "./🧭️on-demand-request/🟦️.ts";
import { type Effect, resolveUiDirtyScope, type UiDirtyScope } from "@semio-tech/framework";
import type { EffectInvocationSink } from "../../🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts";
// #region 🔌️Adapters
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
import { reportDroppedHostEffectsV1 } from "../📣️dropped-host-effects/🟦️.ts";
import { applyOpenWindowEffect } from "./🪟️open-window-effect/🟦️.ts";
import { applyOpenDialogEffect, applySetActiveToolEffect, applySetActiveUtilityEffect } from "./🎛️view-state-effects/🟦️.ts";
import { applyLoadDocumentEffect, applyRequestFileOpenEffect } from "./📥️document-load-effects/🟦️.ts";
import { SelectedFileRegistryV1 } from "./🎟️selected-file-operations/🟦️.ts";
import type { OpenDocumentSession } from "../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";
import { applyDownloadMediaExportEffect, applyIconRenderExportEffect, applyVideoRenderExportEffect } from "./📤️export-effects/🟦️.ts";
import { applyDispatchActionEffect, applyInvokeExtensionEffect, applyRequestMediaFramesEffect } from "./🔁️dispatch-media-and-extension-effects/🟦️.ts";
import { applyReplayShellCommandEffect } from "./🎯️replay-shell-command-effect/🟦️.ts";
import { applyOpenPluginInstanceEffect, applySpawnPluginInstanceEffect } from "./🌱️spawn-and-open-instance-effects/🟦️.ts";
import { useOperationCompletionSubscriptions, useOperationProgressSubscriptions } from "./📡️operation-subscriptions/🟦️.ts";

export type ShellCoreAfterApplyHostEffects = ShellCoreAfterSpawnedSession & ReturnType<typeof useApplyHostEffects>;

//#region FrameworkOsShell
export function useApplyHostEffects(core: ShellCoreAfterSpawnedSession) {
  const {
    catalog, hostMode, dispatch, historyStore, loadedPlugins,
    session, applyHistoryPatch, leftoverReplaceRefreshBodiesV1, applyLeftoverInteractionView, refreshHistorySnapshot,
    spacePrograms, liveDialogRef, clipboardFragmentRef, settleOperation, sessionWorkRef, sealedInstancesRef,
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
  const [selectedFileOperations] = useState(() => new SelectedFileRegistryV1<OpenDocumentSession["plugin"], OpenDocumentSession>());
  const applyHostEffects = useCallback(
    async (effects: readonly Effect[], baseSession: ActiveSession, uiScope: UiDirtyScope | undefined, effectOwner: ReturnType<typeof captureEffectOwner>, windowViewInputBody?: string) => {
      const effectOrigin = effectOwner.presentation;
      if (effects.length === 0 && sealedInstancesRef.current.sealed(effectOwner.plugin, baseSession.pluginId, baseSession.instanceId)) return;
      if (dropForSealedInstance(effectOwner.plugin, baseSession, "host effects", `${effects.length} effect(s)`)) return;
      if (refusesAgentReplacementV1(baseSession.pluginId, baseSession.instanceId, effectOwner.inputSeq, undefined, effects)) {
        showTransientNoticeRef.current(agentReplacementHeldTextV1(uiLocaleRef.current), "warning");
        return;
      }
      const applyDeferredResponse: EffectInvocationSink = async (response, target) => {
        applyHistoryPatch(response.historyPatch, false, { pluginId: target.pluginId, instanceId: target.instanceId });
        applyLeftoverInteractionView(response.output);
        const started = startedTypedOperationV1(response.output);
        if (started) noteShellOperationCauseV1(target.pluginId, target.instanceId, started.operation, effectOwner.inputSeq);
        await applyHostEffects(response.requestedEffects ?? [], target, resolveUiDirtyScope(response.uiScope), effectOwner);
      };
      let nextViewState = baseSession.viewState;
      for (const effect of effects) {
        if (!isCurrentEffectOwner(effectOwner)) { reportDroppedHostEffectsV1(effects, uiLocaleRef.current, (text, kind, code) => showTransientNoticeRef.current(text, kind, code)); return; }
        if (effect === "requestSync") continue;
        if ("notify" in effect) {
          if (effect.notify.message) showTransientNoticeRef.current(effect.notify.message, "warning");
          continue;
        }
        if ("clipboardWrite" in effect) {
          clipboardFragmentRef.current = clipboardWriteFragmentFromEffect(effect);
          void writeSystemClipboardText(clipboardFragmentRef.current);
          continue;
        }
        if ("setPanel" in effect) {
          nextViewState = { ...nextViewState, panelJson: effect.setPanel.panelJson };
          continue;
        }
        if ("setActiveUtility" in effect) {
          nextViewState = applySetActiveUtilityEffect({ writeUtilityRegister, activeWindowIdRef, effect, nextViewState });
          continue;
        }
        if ("setActiveTool" in effect) {
          nextViewState = applySetActiveToolEffect({ writeToolRegister, effect, nextViewState });
          continue;
        }
        if ("openWindow" in effect) {
          applyOpenWindowEffect({ core, effect, baseSession, applyDeferredResponse, effectOwner });
          continue;
        }
        if ("openDialog" in effect) {
          applyOpenDialogEffect({ shellStateRef, spawnedAppsRef, makeOwnedDialog, liveDialogRef, dispatch, effect, baseSession, effectOrigin });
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
          if (!loaded) break;
          continue;
        }
        if ("openExternalUrl" in effect) {
          window.open(effect.openExternalUrl.url, "_blank", "noopener,noreferrer");
          continue;
        }
        if ("downloadMediaExport" in effect) {
          await applyDownloadMediaExportEffect({ segmentedDownloadAbortRef, isCurrentEffectOwner, effect, baseSession, effectOwner });
          continue;
        }
        if ("videoRenderExport" in effect) {
          applyVideoRenderExportEffect({ catalog, uiLocaleRef, showTransientNoticeRef, effect, baseSession });
          continue;
        }
        if ("iconRenderExport" in effect) {
          void applyIconRenderExportEffect({ effect, baseSession, uiLocaleRef, showTransientNoticeRef });
          continue;
        }
        if ("requestFileOpen" in effect) {
          await applyRequestFileOpenEffect({ loadedPlugins, isCurrentEffectOwner, resolvedTargetViewState, effect, baseSession, core, applyDeferredResponse, effectOwner, selectedFileOperations });
          continue;
        }
        if ("dispatchAction" in effect) {
          applyDispatchActionEffect({ loadedPluginsRef, documentLoadGateRef: core.documentLoadGateRef, isCurrentEffectOwner, resolvedTargetViewState, effect, baseSession, applyDeferredResponse, effectOwner });
          continue;
        }
        if ("requestServiceOperation" in effect) {
          await requestServiceOperation(baseSession, effect.requestServiceOperation, () => isCurrentEffectOwner(effectOwner));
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
      if (!isCurrentEffectOwner(effectOwner)) { reportDroppedHostEffectsV1(effects, uiLocaleRef.current, (text, kind, code) => showTransientNoticeRef.current(text, kind, code)); return; }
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
        return;
      }
      const viewStateRewrittenByEffects = nextViewState !== baseSession.viewState;
      const isSpawnedPluginSession = hostMode && !shellDialogSessionIsCurrentV1(baseSession, shellStateRef.current.pluginRuntime.session);
      dispatch({
        type: "SET_SESSION",
        value: (current) => {
          if (!isCurrentEffectOwner(effectOwner) || !shellDialogOriginIsCurrentV1(effectOrigin, captureDialogOrigin(current))) return current;
          if (!current) return current;
          if (isSpawnedPluginSession) return viewStateRewrittenByEffects ? { ...current, viewState: nextViewState } : current;
          if (!shellDialogSessionIsCurrentV1(current, nextSession)) return current;
          return viewStateRewrittenByEffects ? { ...current, viewState: nextViewState } : current;
        },
      });
      const refreshScope = hostEffectRefreshScopeV1(effects, uiScope ?? { kind: "full" }, nextSession.app.windowKinds.map((kind) => kind.bodyKey), windowViewInputBody);
      if (effectOwner.browserActor !== undefined) {
        if (refreshScope.kind !== "none" && isCurrentEffectOwner(effectOwner)) effectOwner.browserActor.refresh(nextSession);
        return;
      }
      if (isSpawnedPluginSession) {
        const spawned = parsePanelState(nextViewState)?.spawnedApps.find((entry) => entry.pluginId === baseSession.pluginId && entry.instanceId === baseSession.instanceId);
        if (spawned) await refreshSpawnedUi(spawned, nextViewState, refreshScope);
      } else if (shellDialogSessionIsCurrentV1(shellStateRef.current.pluginRuntime.session, nextSession)) {
        const windowViewInputChanged = windowViewInputBody !== undefined;
        await refreshUi(nextSession, refreshScope, undefined, windowViewInputChanged || leftoverReplaceRefreshBodiesV1(), windowViewInputChanged || hostEffectsRewriteGuestRenderInputsV1(effects) || nextViewState !== baseSession.viewState);
      }
    },
    [applyHistoryPatch, applyLeftoverInteractionView, catalog,captureDialogOrigin, captureEffectOwner, dropForSealedInstance, isCurrentEffectOwner, loadDocumentPair, makeOwnedDialog, refreshHistorySnapshot, ensureSpawnedPlugin, loadedPlugins, navigateShellUri, refreshSpawnedUi, refreshUi, requestServiceOperation, resolvedTargetViewState, selectedFileOperations, session, writeUtilityRegister, writeToolRegister, spacePrograms, hostMode, hostPorts?.documentAccess],
  );
  core.applyHostEffects = applyHostEffects;
  applyHostEffectsRef.current = applyHostEffects;

  const contributorInstancesRef = core.contributorInstancesRef;
  const contributorRosterKey = JSON.stringify([...contributorInstancesRef.current].map(([key, entry]) => [key, entry.pluginId, entry.instanceId, entry.ownerId]));
  useOperationCompletionSubscriptions({ spawnedWorkspacesRef: core.spawnedWorkspacesRef, session, loadedPluginsRef, settleOperation, applyHistoryPatch, captureProgramEffectOwner, applyLeftoverInteractionView, dropForRetiredInstance, isCurrentEffectOwner, hostMode, spawnedAppsRef, spawnedRosterKey, contributorInstancesRef, contributorRosterKey, showTransientNoticeRef, uiTerminologyRef, applyHostEffects });

  useOperationProgressSubscriptions({ spawnedWorkspacesRef: core.spawnedWorkspacesRef, session, loadedPluginsRef, applyHistoryPatch, captureProgramEffectOwner, dropForRetiredInstance, isCurrentEffectOwner, hostMode, spawnedAppsRef, spawnedRosterKey, contributorInstancesRef, contributorRosterKey, applyHostEffects });

  return {};
}
//#endregion FrameworkOsShell
