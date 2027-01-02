import { useMemo } from "../../⚛️react-port/🟦️.ts";
import { spawnedWindowInstanceIdV1 } from "../🪟️spawned-program/🟦️.ts";
import type { ShellCoreAfterDockAssembly } from "../🏗️dock-assembly/🟦️.ts";
import { useBrandState } from "./🔶️brand/🟦️.tsx";
import { useWindowMenuActions } from "./menu-actions.ts";
import { useSearchItems } from "./🔸️search-items/🟦️.tsx";
import { canKeepGeneratedFolderArtifactV1 } from "../🗂️local-catalog/📥️artifact/generated-folder.ts";
import { documentLibraryModeV1 } from "../🗂️local-documents/🚧️library-mode/🟦️.ts";
import { useModeWindows } from "./🟠️mode-windows/🟦️.tsx";
import { useEffectiveModeLayoutState } from "./🟢️effective-mode-layout/🟦️.tsx";

export type ShellCoreAfterPanelHosting = ShellCoreAfterDockAssembly & ReturnType<typeof usePanelHosting>;

//#region FrameworkOsShell
export function usePanelHosting(core: ShellCoreAfterDockAssembly) {
  const { session, appLabelsOverlay, uiTerminology, uiLocale, onAction, dispatch, resolvedCommands, mobile, onCommand, hostMode, panel, spacePrograms, loadedPlugins, spawnProgram, hostControllerId, activeWindowId, actionPaneExpandedByWindowId, actionPaneStagedArgsByKey, activeUtilityByWindowId, introductionActionWindowSegment, actionPaneFoldedByWindowId, introductionUtilityWindowId, introductionMeasureWindowId, activeSpawnedEntry, activeSpawnedApp, focusedSpawnedId, world3dWindowViewRegistry, spawnedWindowEngagements, spawnedWindowMeasures, onActionStable, utilityGenerationFor, spawnedWindowActivityByWindowId, builtNodeStoreCacheRef, windowIconsById, timeTravelIndicator, introductionUtilityId, localPrograms, selectedSpaceArtifactKinds, onIntentStable, spawnedWindowFaults, currentBrowserActorUi, builtNodeStoreFor, windowMeasuresByWindowId, windowEngagementsByWindowId, windowTitlesById, windowUiByWindowId, primaryWorld3dOwner, world3dWindowViews, instanceFault, windowTreeContext, currentLocalDocumentOwner, currentDocumentRuntimeKey, onBrowserActorIntent, extraWindowInstances, registerRevision, browserActorUiVersion, shellLayout, effectiveModeLayoutRef, mountedWindowIdsRef, sessionRef, unmountedSkippedWindowBodiesRef, refreshUi, dropForRetiredInstance, noteShellCommand, mobilePanel, initialExampleReady, buildPanelSelectionProps, navbarItems } = useBrandState({ core });
  const { effectiveModeLayout, mountedWindowIds, handleActiveWindowChange, handleModeLayoutChange } = useEffectiveModeLayoutState({ activeSpawnedEntry: focusedSpawnedId !== null ? activeSpawnedEntry : undefined, activeSpawnedApp: focusedSpawnedId !== null ? activeSpawnedApp : undefined, spawnedWorkspacesRef: core.spawnedWorkspacesRef, mountedWindowOwnersRef: core.mountedWindowOwnersRef, shellLayout, session, extraWindowInstances, appLabelsOverlay, uiTerminology, uiLocale, effectiveModeLayoutRef, mountedWindowIdsRef, sessionRef, unmountedSkippedWindowBodiesRef, refreshUi, dropForRetiredInstance, dispatch, noteShellCommand });
  const spawned = hostMode && focusedSpawnedId !== null && activeSpawnedApp ? activeSpawnedEntry : undefined;
  const workspace = spawned ? core.spawnedWorkspacesRef.current.read(spawned) : undefined;
  const searchApp = spawned ? activeSpawnedApp : session?.app;
  const searchWindows = useMemo(() => {
    const kinds = new Map(searchApp?.windowKinds.map(kind => [kind.id, kind] as const));
    const instances = new Map(spawned
      ? (workspace?.windows ?? []).map(guest => [spawnedWindowInstanceIdV1(spawned.id, guest.id), guest.windowKindId] as const)
      : extraWindowInstances.map(instance => [instance.id, instance.windowKindId] as const));
    return new Map([...mountedWindowIds].flatMap(id => {
      const kind = kinds.get(instances.get(id) ?? id);
      return kind ? [[id, kind] as const] : [];
    }));
  }, [searchApp, spawned, workspace?.generation, workspace?.windows, extraWindowInstances, mountedWindowIds]);
  const windowMenu = useWindowMenuActions({ app: searchApp, focusedProgram: core.focusedProgram, windows: searchWindows, mountedWindowOwnersRef: core.mountedWindowOwnersRef, dispatch, onAction });
  const { searchItems, commandSearchItems } = useSearchItems({ windowMenu, keysByActionId: core.keysByActionId, session, appLabelsOverlay, uiTerminology, uiLocale, onAction, dispatch, resolvedCommands, mobile, onCommand, hostMode, panel, spacePrograms, loadedPlugins, spawnProgram, hostControllerId, activeWindowId, focusedApp: searchApp, historyUndoBlock: Object.values(core.inferenceHistoryByRuntimeKeyRef.current).some((history) => history.status.canUndo) ? null : core.historyUndoBlock, historyRedoBlock: core.historyRedoBlock });
  const { modeWindows } = useModeWindows({ canKeepPlaybackArtifact: documentLibraryModeV1(core.localDataDir) || canKeepGeneratedFolderArtifactV1(core.localDataDir), programInteractions: core.programInteractions, focusedModeId: core.focusedModeId, utilityRegisterCell: core.utilityRegisterCell, toolRegisters: core.toolRegisters, scope: core.scope, openDocumentSessionsRef: core.openDocumentSessionsRef, spawnedWorkspacesRef: core.spawnedWorkspacesRef, commandSearchItems, searchWindows, spawnedWorkspaceGeneration: activeSpawnedEntry ? core.spawnedWorkspacesRef.current.read(activeSpawnedEntry)?.generation ?? null : null, session, loadedPlugins, actionPaneExpandedByWindowId, actionPaneStagedArgsByKey, activeUtilityByWindowId, introductionActionWindowSegment, actionPaneFoldedByWindowId, introductionUtilityWindowId, introductionMeasureWindowId, dispatch, hostMode, activeSpawnedEntry, activeSpawnedApp, focusedSpawnedId, world3dWindowViewRegistry, appLabelsOverlay, uiTerminology, uiLocale, spawnedWindowEngagements, spawnedWindowMeasures, onActionStable, utilityGenerationFor, spawnedWindowActivityByWindowId, builtNodeStoreCacheRef, windowIconsById, timeTravelIndicator, introductionUtilityId, localPrograms, selectedSpaceArtifactKinds, onIntentStable, spawnedWindowFaults, currentBrowserActorUi, builtNodeStoreFor, windowMeasuresByWindowId, windowEngagementsByWindowId, windowTitlesById, windowUiByWindowId, primaryWorld3dOwner, world3dWindowViews, instanceFault, windowTreeContext, currentLocalDocumentOwner, currentDocumentRuntimeKey, onBrowserActorIntent, extraWindowInstances, registerRevision, browserActorUiVersion, panel });
  return {
    mobilePanel, initialExampleReady, buildPanelSelectionProps, navbarItems, searchItems, modeWindows, windowMenu,
    effectiveModeLayout, handleActiveWindowChange, handleModeLayoutChange
  };
}

//#endregion FrameworkOsShell
