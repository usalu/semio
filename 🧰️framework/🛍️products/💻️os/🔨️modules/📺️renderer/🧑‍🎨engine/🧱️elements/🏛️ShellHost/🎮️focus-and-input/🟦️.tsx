import type { ShellCoreAfterPluginLifecycle } from "../🚀️plugin-lifecycle/🟦️.ts";
import { useFocusedProgramAndIntroductionState } from "./🎯️focused-program-and-introduction/🟦️.tsx";
import { useBrowserActorViewAndContextMenu, useUtilityAndToolRegisters } from "./⌨️registers-and-context-menu/🟦️.tsx";
import { useEffect, useRef } from "../../⚛️react-port/🟦️.ts";
import { initialWindowUtilityWrites, modeUtilityWrites, type ModeUtilityMemory } from "@semio-tech/framework-manifest/utilities/initial";

export type ShellCoreAfterFocusAndInput = ShellCoreAfterPluginLifecycle & ReturnType<typeof useFocusAndInput>;

//#region FrameworkOsShell
export function useFocusAndInput(core: ShellCoreAfterPluginLifecycle) {
  const { utilityRegisterCell, bumpRegisterRevision, activeUtilityByWindowIdRef, dispatch, toolRegisterRef, activeToolIdRef, focusedToolMeasuresByToolId, activeWindowId, actionPaneExpandedByWindowId, actionPaneStagedArgsByKey, introductionStepIndex, introductionCompletedInteractions, tutorialPlaying, tutorialRecording, shellState, overlayDialog, isCurrentDialogOrigin, closeOwnedDialog, session, sessionRef, loadedPluginsRef, localInteraction, dropForRetiredInstance, loadedPlugins, scope, dismissedIntroductionAppIdsRef, persistIntroductionSeen, introductionSeenKey, activeIntroductionRef, expandedCommandId, commandStagedArgsByCommandId, uiLocale, uiTerminology, identityRef, extraWindowInstancesRef, openDocumentSessionsRef, panel, hostMode, backboneWorkerRef, spaceArtifactCreationOwnersRef, closeDocumentRef, browserActorUiByRuntimeKeyRef, backboneWorkerStreamsDetachRef, extensionFetchAbortRef, segmentedDownloadAbortRef, hubSessionPortRef, backgroundSpaceIndexSessionsRef, documentAttachmentLanesRef, directoryHomeOwnerRef, retireDirectoryHomeOwner, directoryHomeRetirementRef, spawnedAppsRef, contributorPassesRef, externalSlotNodesRef, contributorInstancesRef, brand, activeAppTitle, primaryPluginId, installPlugin, registry, pluginArtifactRebuiltAtRef, reloadPlugin, uninstallPlugin, pluginSource, uiLocaleRef, uiTerminologyRef, activeSpawnedEntry, spawnedIds, spawnedRosterKey, activeSpawnedApp, focusedProgram, boardSessionFactory, focusedApp, focusedSpawnedId, focusedPanelBodyStores, toolRunPanelNode, focusedModeId, focusedHistoryV1, historyCanUndo, historyCheckpointId, focusedTimeTravel, focusedReprojection, focusedHistoryEntries, timeTravelIndicator, focusedWindowInstancesRef, activeIntroduction, activeTutorials, tutorialRecorderAvailable, inputLedgerRef, refusalNoticeThrottleRef, hubIdentityGateRef, hubIdentitySettleRef, registerRevision, utilityGenerationFor } = useFocusedProgramAndIntroductionState({ core });
  const { resolvedTargetViewState, pendingDocumentOpeningPublicationRef, activeWindowIdRef, injectActiveTool, writeUtilityRegister, writeToolRegister, toolGeneration, toolMeasuresByToolIdRef, effectiveModeLayoutRef, actionPaneExpandedByWindowIdRef, actionPaneStagedArgsByKeyRef, startTutorialRef, stopTutorialRef, toggleTutorialRecordingRef, tutorialDrivenRef, tutorialPlayingRef, tutorialRecordingRef, tutorialRecorderRef, tutorialRecorderStartingRef, publishLocalInteraction, observeLocalInteraction, dismissIntroduction, completeIntroductionInteraction, expandedCommandIdRef, commandStagedArgsByCommandIdRef, injectActiveUtility } = useUtilityAndToolRegisters({ utilityRegisterCell, bumpRegisterRevision, activeUtilityByWindowIdRef, dispatch, toolRegisterRef, activeToolIdRef, focusedToolMeasuresByToolId, activeWindowId, actionPaneExpandedByWindowId, actionPaneStagedArgsByKey, introductionStepIndex, introductionCompletedInteractions, tutorialPlaying, tutorialRecording, shellState, core, overlayDialog, isCurrentDialogOrigin, closeOwnedDialog, session, sessionRef, loadedPluginsRef, localInteraction, dropForRetiredInstance, loadedPlugins, scope, dismissedIntroductionAppIdsRef, persistIntroductionSeen, introductionSeenKey, activeIntroductionRef, expandedCommandId, commandStagedArgsByCommandId, uiLocale, uiTerminology, identityRef, extraWindowInstancesRef });
  const { postBrowserActorViewState, requestContextMenu } = useBrowserActorViewAndContextMenu({ resolvedTargetViewState, pendingDocumentOpeningPublicationRef, openDocumentSessionsRef, session, dispatch, panel, hostMode, backboneWorkerRef, spaceArtifactCreationOwnersRef, closeDocumentRef, browserActorUiByRuntimeKeyRef, backboneWorkerStreamsDetachRef, extensionFetchAbortRef, segmentedDownloadAbortRef, hubSessionPortRef, backgroundSpaceIndexSessionsRef, documentAttachmentLanesRef, directoryHomeOwnerRef, retireDirectoryHomeOwner, directoryHomeRetirementRef, sessionRef, loadedPluginsRef, spawnedAppsRef, contributorPassesRef, externalSlotNodesRef, contributorInstancesRef, scope, brand, activeAppTitle, primaryPluginId, installPlugin, registry, pluginArtifactRebuiltAtRef, reloadPlugin, uninstallPlugin, pluginSource, loadedPlugins, uiLocaleRef, uiTerminologyRef, extraWindowInstancesRef, activeUtilityByWindowIdRef, activeWindowIdRef, activeToolIdRef, injectActiveTool });
  const modeUtilityMemoryRef = useRef<ModeUtilityMemory | null>(null);
  useEffect(() => {
    if (!focusedApp) return;
    const writes = [...initialWindowUtilityWrites(focusedWindowInstancesRef.current, focusedApp.windowKinds, activeUtilityByWindowIdRef.current, activeToolIdRef.current)];
    for (const { windowId, utilityId } of writes) writeUtilityRegister(windowId, utilityId, null);
    const shared = modeUtilityWrites({ owner: `${focusedSpawnedId ?? session?.instanceId ?? ""}:${focusedApp.id}`, modeId: focusedModeId, modeIds: focusedApp.modes.map((mode) => mode.id), windows: focusedWindowInstancesRef.current, kinds: focusedApp.windowKinds, utilities: focusedApp.utilities ?? [], activeUtilityByWindowId: activeUtilityByWindowIdRef.current }, modeUtilityMemoryRef.current);
    modeUtilityMemoryRef.current = shared.memory;
    for (const { windowId, utilityId } of shared.writes) writeUtilityRegister(windowId, utilityId, null);
    writes.push(...shared.writes);
    if (writes.length && focusedSpawnedId === null && session) void core.refreshUiRef.current?.(session, { kind: "full" }).catch(() => undefined);
  });
  return {
    panel, activeSpawnedEntry, spawnedIds, spawnedRosterKey, activeSpawnedApp, focusedProgram, boardSessionFactory,
    focusedApp, focusedSpawnedId, focusedPanelBodyStores, toolRunPanelNode, focusedToolMeasuresByToolId, focusedModeId,
    focusedHistoryV1, historyCanUndo, historyCheckpointId, focusedTimeTravel, focusedReprojection, focusedHistoryEntries,
    timeTravelIndicator, focusedWindowInstancesRef, activeIntroduction, activeTutorials, tutorialRecorderAvailable,
    activeToolIdRef, inputLedgerRef, refusalNoticeThrottleRef, hubIdentityGateRef, hubIdentitySettleRef,
    registerRevision, bumpRegisterRevision, utilityRegisterCell, toolRegisterRef, utilityGenerationFor, writeUtilityRegister, writeToolRegister,
    toolGeneration, toolMeasuresByToolIdRef, activeWindowIdRef, effectiveModeLayoutRef, actionPaneExpandedByWindowIdRef,
    actionPaneStagedArgsByKeyRef, startTutorialRef, stopTutorialRef, toggleTutorialRecordingRef, tutorialDrivenRef,
    tutorialPlayingRef, tutorialRecordingRef, tutorialRecorderRef, tutorialRecorderStartingRef, publishLocalInteraction,
    observeLocalInteraction, dismissIntroduction, completeIntroductionInteraction, expandedCommandIdRef,
    commandStagedArgsByCommandIdRef, pendingDocumentOpeningPublicationRef, injectActiveTool, injectActiveUtility,
    resolvedTargetViewState, postBrowserActorViewState, requestContextMenu
  };
}

//#endregion FrameworkOsShell
