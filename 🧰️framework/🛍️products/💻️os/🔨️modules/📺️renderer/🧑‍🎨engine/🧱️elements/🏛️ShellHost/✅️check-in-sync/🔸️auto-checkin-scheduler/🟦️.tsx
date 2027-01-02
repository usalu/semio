/** 🔸️ The auto checkin scheduler phase of useCheckInAndSync. */
import { useShellSite } from "../../../🧭️SiteNavigation/🟦️.tsx";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef } from "../../../⚛️react-port/🟦️.ts";
import { buildFrameworkSyncUtilities } from "@semio-tech/framework/backbone";
import { staticSiteSyncNoticeV1, staticSiteV1 } from "../../../🛠️ShellHelpers/🧊️static-site/🟦️.ts";
import { type PanelTabNode, singleTreeLeaf } from "@semio-tech/ui-react";
import { selectQuarantinedConflicts } from "../../../🐚️Shell/🕹️shell-store/🟦️.ts";
import { panelTabDefinitionToNode, partitionFrameworkHistoryPanelTab } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { AutoCheckinScheduler, checkpointOnCloseKeyV1, useCheckpointOnCloseV1, syncPillText } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { notSharedTextV1 } from "../../../🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import { shellHistoryCursorDomV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { shellTabIcon } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { SyncAttachCard } from "../../../🔄️ShellSync/🟦️.tsx";
import { UTILITY_CATEGORY_ICON_ID } from "../../../🎛️UtilityTree/🟦️.tsx";
import { shellUncommittedEditCountV1 } from "../../🏁️operation-settle/🟦️.ts";
import { SPACE_INDEX_DOCUMENT_ID } from "../../🧾️space-artifact-creation/🟦️.ts";
import type { useHostModeState } from "../🔶️host-mode/🟦️.tsx";
import type { ShellCoreAfterDocumentTransferAndTabs } from "../../📤️document-transfer-tabs/🟦️.tsx";
import { SharedCheckpointPanelV1 } from "../🔍️checkpoint/panel.tsx";

/** 🔹 Builds autoCheckinSchedulerRef, uncommittedEditCountRef, closingSpaceId, historyDomElementRef of useCheckInAndSync. */
export function useAutoCheckinSchedulerState({ core, hubSessionPresence, setPayloadTransferPaused, previousCheckpointIdRef, historyCheckpointId, checkpointDispatchedRef, currentDocumentRuntimeKey, requestHubCheckIn, openSpaceIdRef, currentDocumentId, touchSpaceIndexArtifact, isEditorSession, dispatchCheckpoint, focusedHistoryV1, historyStore, session, dispatchCheckpointRef, uiTerminology, uiLocale, focusedApp, focusedPanelBodyStores, onAction, appLabelsOverlay, treeWindowHost, panelTreeConfigCacheRef, focusedBrowserActorPanels, treeWindowGeneration, shellState, syncBackboneUri, syncStatusByDocumentId, syncPillState, syncCardKind, syncDraftPath, dispatch, attachSyncTarget, detachSyncBackbone, browseSyncBackbonePath, setBlobUploadPaused }: { core:ShellCoreAfterDocumentTransferAndTabs } & Pick<ReturnType<typeof useHostModeState>, "hubSessionPresence" | "setPayloadTransferPaused" | "previousCheckpointIdRef" | "historyCheckpointId" | "checkpointDispatchedRef" | "currentDocumentRuntimeKey" | "requestHubCheckIn" | "openSpaceIdRef" | "currentDocumentId" | "touchSpaceIndexArtifact" | "isEditorSession" | "dispatchCheckpoint" | "focusedHistoryV1" | "historyStore" | "session" | "dispatchCheckpointRef" | "uiTerminology" | "uiLocale" | "focusedApp" | "focusedPanelBodyStores" | "onAction" | "appLabelsOverlay" | "treeWindowHost" | "panelTreeConfigCacheRef" | "focusedBrowserActorPanels" | "treeWindowGeneration" | "shellState" | "syncBackboneUri" | "syncStatusByDocumentId" | "syncPillState" | "syncCardKind" | "syncDraftPath" | "dispatch" | "attachSyncTarget" | "detachSyncBackbone" | "browseSyncBackbonePath" | "setBlobUploadPaused">) {
  useEffect(() => {
    const previous = previousCheckpointIdRef.current;
    const next = historyCheckpointId;
    previousCheckpointIdRef.current = next;
    if (!checkpointDispatchedRef.current || !next || next === previous) return;
    checkpointDispatchedRef.current = false;
    if (currentDocumentRuntimeKey !== null) requestHubCheckIn(currentDocumentRuntimeKey);
    const spaceId = openSpaceIdRef.current;
    if (spaceId && currentDocumentId && currentDocumentId !== SPACE_INDEX_DOCUMENT_ID) {
      void touchSpaceIndexArtifact(spaceId, currentDocumentId);
    }
  }, [historyCheckpointId, currentDocumentId, currentDocumentRuntimeKey, requestHubCheckIn, touchSpaceIndexArtifact]);

  const autoCheckinSchedulerRef = useRef<AutoCheckinScheduler | null>(null);
  useEffect(() => {
    if (!isEditorSession || !currentDocumentId) {
      autoCheckinSchedulerRef.current = null;
      return;
    }
    const scheduler: AutoCheckinScheduler = new AutoCheckinScheduler(() => {
      if (!dispatchCheckpoint("auto", "automatic")) scheduler.defer();
    });
    autoCheckinSchedulerRef.current = scheduler;
    return () => scheduler.cancel();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [isEditorSession, currentDocumentId, dispatchCheckpoint]);
  const uncommittedEditCountRef = useRef(0);
  useEffect(() => {
    let notified: number | null = null;
    const observe = (): void => {
      const count = shellUncommittedEditCountV1(focusedHistoryV1().entries);
      uncommittedEditCountRef.current = count;
      if (count === notified) return;
      notified = count;
      autoCheckinSchedulerRef.current?.notify(count);
    };
    observe();
    return historyStore.subscribe(observe);
  }, [historyStore, focusedHistoryV1]);

  const closingSpaceId = openSpaceIdRef.current;
  useCheckpointOnCloseV1(checkpointOnCloseKeyV1(isEditorSession, session, currentDocumentId), () => {
    if (uncommittedEditCountRef.current === 0) return;
    dispatchCheckpoint("auto", "automatic");
    if (closingSpaceId && currentDocumentId && currentDocumentId !== SPACE_INDEX_DOCUMENT_ID) void touchSpaceIndexArtifact(closingSpaceId, currentDocumentId);
  });

  dispatchCheckpointRef.current = dispatchCheckpoint;
  //#endregion 🔖️CheckIn

  /** 🧾️ `data-history-json` on the shell root follows the focused program's history straight from the store — written on
   * the element, never through a shell render. */
  const historyDomElementRef = useRef<HTMLDivElement | null>(null);
  const publishHistoryDomRef = useRef<() => void>(() => undefined);
  publishHistoryDomRef.current = () => historyDomElementRef.current?.setAttribute("data-history-json", JSON.stringify(shellHistoryCursorDomV1(focusedHistoryV1(), { terminology: uiTerminology, locale: uiLocale })));
  const historyDomRef = useCallback((element: HTMLDivElement | null) => {
    historyDomElementRef.current = element;
    publishHistoryDomRef.current();
  }, []);
  useLayoutEffect(() => {
    publishHistoryDomRef.current();
    return historyStore.subscribe(() => publishHistoryDomRef.current());
  }, [historyStore, focusedHistoryV1, uiTerminology, uiLocale]);

  //#region 🧰️FooterUtilityLeaves — bottom-right's History leaf: the framework-injected `framework.panel.history` tab
  const frameworkHistoryTab = useMemo((): PanelTabNode | null => {
    const tab = session && focusedApp ? partitionFrameworkHistoryPanelTab(focusedApp.panelTabs).history : undefined;
    return tab === undefined ? null : panelTabDefinitionToNode(tab, tab.group, focusedPanelBodyStores, onAction, 1, appLabelsOverlay, uiTerminology, uiLocale, treeWindowHost, panelTreeConfigCacheRef.current, focusedBrowserActorPanels);
  }, [appLabelsOverlay, focusedBrowserActorPanels, onAction, focusedPanelBodyStores, session, focusedApp, uiTerminology, uiLocale, treeWindowHost, treeWindowGeneration]);
  //#endregion 🧰️FooterUtilityLeaves

  //#region 🔄️SyncLeaf — bottom-left's sync tab, replacing the old floating footer SyncAttachCard.
  const quarantinedConflicts = useMemo(() => selectQuarantinedConflicts(shellState), [shellState]);
  const site = useShellSite();
  const frameworkSyncTab = useMemo((): PanelTabNode | null => {
    if (import.meta.env?.VITE_S_SYNC_TAB === "hidden") return null;
    if (site && !(syncPillState.kind === "unsaved" && syncPillState.failure !== null)) return null;
    const hub = hubSessionPresence !== "none";
    const syncUtilities = buildFrameworkSyncUtilities(syncBackboneUri).filter((utility) => hub || utility.pressed || utility.id !== "framework.sync.remote");
    if (!syncUtilities.length) return null;
    const syncStatus = syncBackboneUri ? (syncStatusByDocumentId[syncBackboneUri.replace(/^actor:\/\//, "")] ?? null) : null;
    return singleTreeLeaf({
      id: "s-sync-status",
      icon: shellTabIcon(UTILITY_CATEGORY_ICON_ID.sync),
      name: notSharedTextV1(syncStatus, uiLocale) ?? syncPillText(syncPillState, uiLocale, hub),
      order: 0,
      tree: {
        sections: [
          {
            id: "framework.sync.root",
            label: "",
            items: [
              {
                id: "framework.sync.card",
                label: "",
                control: staticSiteV1() ? (
                  <p className="text-sm">{staticSiteSyncNoticeV1(uiLocale)}</p>
                ) : (
                  <>
                  <SyncAttachCard
                    uiLocale={uiLocale}
                    onPayloadTransferPaused={(paused) => (syncBackboneUri ? setPayloadTransferPaused(syncBackboneUri.replace(/^actor:\/\//, ""), paused) : undefined)}
                    activeUri={syncBackboneUri}
                    cardKind={syncCardKind}
                    draftPath={syncDraftPath}
                    syncUtilities={syncUtilities}
                    status={syncStatus}
                    quarantinedConflicts={quarantinedConflicts}
                    onAction={onAction}
                    onDraftPathChange={(value) => dispatch({ type: "SET_SYNC_DRAFT_PATH", value })}
                    onClose={() => dispatch({ type: "SET_SYNC_CARD_KIND", value: null })}
                    onAttach={attachSyncTarget}
                    onDetach={detachSyncBackbone}
                    onBlobUploadPaused={(paused) => (syncBackboneUri ? setBlobUploadPaused(syncBackboneUri.replace(/^actor:\/\//, ""), paused) : undefined)}
                    onBrowsePath={() => (syncCardKind === "folder" ? browseSyncBackbonePath("folder") : syncCardKind === "file" ? browseSyncBackbonePath("file") : undefined)}
                  />
                  <SharedCheckpointPanelV1 core={core} runtimeKey={currentDocumentRuntimeKey} locale={uiLocale}/>
                  </>
                ),
              },
            ],
          },
        ],
      },
    });
  }, [core, currentDocumentRuntimeKey, site, attachSyncTarget, browseSyncBackbonePath, detachSyncBackbone, setBlobUploadPaused, onAction, syncBackboneUri, syncCardKind, syncDraftPath, syncStatusByDocumentId, syncPillState, hubSessionPresence, quarantinedConflicts, uiLocale]);
  return { historyDomRef, frameworkHistoryTab, frameworkSyncTab };
}
