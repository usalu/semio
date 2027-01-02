import type { ShellCoreAfterDocumentTransferAndTabs } from "../📤️document-transfer-tabs/🟦️.tsx";
import { useHostModeState } from "./🔶️host-mode/🟦️.tsx";
import { useAutoCheckinSchedulerState } from "./🔸️auto-checkin-scheduler/🟦️.tsx";

export type ShellCoreAfterCheckInAndSync = ShellCoreAfterDocumentTransferAndTabs & ReturnType<typeof useCheckInAndSync>;
export function useCheckInAndSync(core: ShellCoreAfterDocumentTransferAndTabs) {
  const { setPayloadTransferPaused, currentSavedState, previousCheckpointIdRef, historyCheckpointId, checkpointDispatchedRef, currentDocumentRuntimeKey, requestHubCheckIn, openSpaceIdRef, currentDocumentId, touchSpaceIndexArtifact, isEditorSession, dispatchCheckpoint, focusedHistoryV1, historyStore, session, dispatchCheckpointRef, uiTerminology, uiLocale, focusedApp, focusedPanelBodyStores, onAction, appLabelsOverlay, treeWindowHost, panelTreeConfigCacheRef, focusedBrowserActorPanels, treeWindowGeneration, shellState, syncBackboneUri, syncStatusByDocumentId, syncPillState, syncCardKind, syncDraftPath, dispatch, attachSyncTarget, detachSyncBackbone, setBlobUploadPaused, browseSyncBackbonePath, selectedSpaceArtifactCreationCatalog, selectedSpaceArtifactKinds, artifactCreationChoiceRevisionRef, presencePeers, rowActionRefusals, timeTravelPeers, hubConnectionStatuses, hubSessionPresence, hubLink, openHubWorkspace, routeAdmission, routeAdmissionNotice, hubOnlineUserIds, cancelHubCheckIn, dismissHubCheckIn, currentCheckIn } = useHostModeState({ core });
  const { historyDomRef, frameworkHistoryTab, frameworkSyncTab } = useAutoCheckinSchedulerState({ core, hubSessionPresence, setPayloadTransferPaused, previousCheckpointIdRef, historyCheckpointId, checkpointDispatchedRef, currentDocumentRuntimeKey, requestHubCheckIn, openSpaceIdRef, currentDocumentId, touchSpaceIndexArtifact, isEditorSession, dispatchCheckpoint, focusedHistoryV1, historyStore, session, dispatchCheckpointRef, uiTerminology, uiLocale, focusedApp, focusedPanelBodyStores, onAction, appLabelsOverlay, treeWindowHost, panelTreeConfigCacheRef, focusedBrowserActorPanels, treeWindowGeneration, shellState, syncBackboneUri, syncStatusByDocumentId, syncPillState, syncCardKind, syncDraftPath, dispatch, attachSyncTarget, detachSyncBackbone, setBlobUploadPaused, browseSyncBackbonePath });
  return {
    currentSavedState, selectedSpaceArtifactCreationCatalog, selectedSpaceArtifactKinds, artifactCreationChoiceRevisionRef, presencePeers,
    rowActionRefusals, timeTravelPeers, hubConnectionStatuses, hubSessionPresence, hubLink, openHubWorkspace,
    routeAdmission, routeAdmissionNotice, hubOnlineUserIds, cancelHubCheckIn, dismissHubCheckIn, currentCheckIn,
    historyDomRef, frameworkHistoryTab, frameworkSyncTab
  };
}
