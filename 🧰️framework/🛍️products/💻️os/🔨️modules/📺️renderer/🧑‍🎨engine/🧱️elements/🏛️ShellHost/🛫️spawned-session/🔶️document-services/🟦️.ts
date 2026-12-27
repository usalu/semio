/** 🔶️ The document services phase of useSpawnedSession. */
import { useCallback, useEffect, useRef } from "../../../⚛️react-port/🟦️.ts";
import { panelTabKindId, pendingWindowUiNode, windowLayoutWindowIdsV1, type BuiltNode, type UiDirtyScope, type WindowEngagement, type WindowMeasure } from "@semio-tech/framework";
import { focusedProgramKeyV1, programKeyedEntriesV1, withProgramEntriesV1, spawnedProgramViewStateV1, guestActiveUtilityByWindowIdV1, guestWindowIdV1, spawnedGuestBodyKeyOfV1, treeWindowViewFieldsOfProgramV1, spawnedWindowInstanceIdV1 } from "../../🪟️spawned-program/🟦️.ts";
import type { WindowLayoutNode } from "@semio-tech/ui-layout";
import { sessionProgramsV1 } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import type { ViewModel } from "../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import { flattenPanelTabLeaves } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { applyUiRefreshResponseToCache, buildUiRefreshRequest, mergeRecordPreservingIdentity, mountedFocusWindowId } from "../../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { type SpawnedAppEntry } from "../../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import { isPluginInstanceRetiredV1 } from "../../../🔌️PluginRuntime/🟦️.tsx";
import { liveInstanceWindowFaultV1 } from "../../🩺️fault/🟦️.ts";
import { publishBuiltNodesV1, publishPanelBodiesV1 } from "../../🧱️built-node-stores/🟦️.ts";
import { coalesceSpawnedRefreshV1 } from "./🧵️refresh-coalescing/🟦️.ts";
import type { ShellCoreAfterContributionsAndRefresh } from "../../🔁️contributions-refresh/🟦️.ts";

/** 🔷 Builds documentServices, scope, hostMode, dispatch of useSpawnedSession. */
export function useDocumentServicesState({ core }: { readonly core: ShellCoreAfterContributionsAndRefresh }) {
  const {
    documentServices, scope, hostMode, dispatch, loadedPlugins, session, uiLocale, uiTerminology, applyHistoryPatch,
    leftoverReplaceRefreshBodiesV1, applyLeftoverInteractionView, hostApp, landingAppId, appLabelsOverlay, shellLayout,
    spawnedRefreshSlotsRef, extraWindowCounterRef, extraWindowInstancesRef, sessionWorkRef, sealedInstancesRef,
    sessionSwitchGateRef, setSurfaceSwitchBusy, spawnedRefreshLedgerRef, rememberOpenSpaceId,
    openInstanceIdRef, sessionRef, shellSessionLaneRef, builtNodeStoreCacheRef, backboneWorkerRef, identity, identityRef,
    verifiedSessionAuthorityRef, showTransientNoticeRef, openDocumentRef, closeDocumentRef, documentAttachmentLanesRef,
    inferencePortEpochRef, inferencePortOwnerRef, inferencePortAuthorityRef, retiredSessionDocumentOwnersRef,
    inferencePortOpeningRef, openDocumentSessionsRef, browserActorUiByRuntimeKeyRef, loadedPluginsRef,
    pluginSupervisorByIdRef, reportRefreshFault, documentServiceInventoryRef, ensureBackboneWorker,
    establishPrimaryWithShardRetry, panel, spawnedIdsRef, focusedProgram, focusedApp, focusedSpawnedId,
    activeUtilityByWindowIdRef, activeToolIdRef, writeToolRegister, activeWindowIdRef, shellStateRef,
    injectActiveUtility, publishContributions, refreshUi, treeWindowSchedulerRef, spawnedWorkspacesRef
  } = core;
  const focusedBinding = focusedSpawnedId ? panel?.spawnedApps.find(entry => entry.id === focusedSpawnedId) : undefined;
  const scopedLayout = focusedSpawnedId && shellLayout && focusedBinding ? { owner: focusedSpawnedId, generation: spawnedWorkspacesRef.current.read(focusedBinding)?.generation, mounted: windowLayoutWindowIdsV1(shellLayout) } : null;
  const scopedLayoutRef = useRef(scopedLayout);
  scopedLayoutRef.current = scopedLayout;
  const scopedLayoutKey = scopedLayout === null ? null : JSON.stringify([scopedLayout.owner, scopedLayout.generation, [...scopedLayout.mounted].sort()]);
  /** 🔁️ The instance each spawned program id last finished a full refresh for: a different instance under the same id means the program was replaced in place. */
  const refreshedInstanceByProgramRef = useRef(new Map<string, number>());
  const refreshSpawnedUiPass = useCallback(
    async (spawned: SpawnedAppEntry, viewState: ViewModel) => {
      const loadedPlugins = loadedPluginsRef.current;
      const pluginEntry = loadedPlugins.find((entry) => entry.handle.pluginId === spawned.pluginId);
      const plugin = pluginEntry?.handle;
      const app = pluginEntry?.manifest.apps.find((candidate) => candidate.id === spawned.appId);
      if (!plugin || !app) {
        console.warn("[os-shell] refreshSpawnedUi: plugin/app unavailable", { pluginId: spawned.pluginId, appId: spawned.appId });
        const unavailableWindowId = spawnedWindowInstanceIdV1(spawned.id, "main");
        publishBuiltNodesV1(builtNodeStoreCacheRef.current, [[`spawned:${unavailableWindowId}`, { ...pendingWindowUiNode(), activity: "idle", component: { type: "text", value: `Plugin unavailable: ${spawned.pluginId}/${spawned.appId}`, emphasize: null, dataAttributes: null } } satisfies BuiltNode]]);
        dispatch({ type: "SET_SPAWNED_WINDOW_ACTIVITY", value: { [unavailableWindowId]: "idle" } });
        dispatch({ type: "SET_SPAWNED_WINDOW_ENGAGEMENTS", value: {} });
        dispatch({ type: "SET_SPAWNED_WINDOW_MEASURES", value: {} });
        return;
      }
      const workspace = spawnedWorkspacesRef.current.read(spawned);
      if (!workspace) return;
      const spawnedSeed = `${spawned.pluginId}:${spawned.appId}:${spawned.instanceId}`;
      const ledger = spawnedRefreshLedgerRef.current;
      const cache = ledger.enter(spawned.id, spawnedSeed);
      const seedIsCurrent = () => ledger.current(spawned.id, spawnedSeed) && spawnedWorkspacesRef.current.read(spawned)?.generation === workspace.generation;
      const declared = workspace.windows;
      const layout = scopedLayoutRef.current;
      const windowKinds = layout?.owner === spawned.id
        ? declared.filter((instance) => layout.mounted.has(spawnedWindowInstanceIdV1(spawned.id, instance.id)))
        : declared;
      const guestActiveWindowId = mountedFocusWindowId(windowKinds, guestWindowIdV1(activeWindowIdRef.current, spawnedIdsRef.current)) ?? windowKinds[0]?.id;
      const panelTabLeaves = flattenPanelTabLeaves(app.panelTabs);
      const panelBodyKeys = panelTabLeaves.flatMap((tab) => (tab.bodyKey ? [tab.bodyKey] : []));
      const fullViewState: ViewModel = injectActiveUtility(
        {
          ...spawnedProgramViewStateV1(viewState, app, workspace.activeModeId),
          locale: uiLocale,
          terminology: uiTerminology,
          windowId: guestActiveWindowId,
          focusedWindowId: guestActiveWindowId,
          activeWindowKindId: windowKinds.find((instance) => instance.id === guestActiveWindowId)?.windowKindId,
          windowInstances: windowKinds.map((instance) => ({ id: instance.id, windowKindId: instance.windowKindId })),
          activeUtilityByWindowId: guestActiveUtilityByWindowIdV1(activeUtilityByWindowIdRef.current, spawned.id, spawnedIdsRef.current),
          ...treeWindowViewFieldsOfProgramV1(treeWindowSchedulerRef.current!.viewStateFields(), spawned.id, spawnedIdsRef.current, spawnedGuestBodyKeyOfV1(windowKinds, panelBodyKeys)),
        },
        guestActiveWindowId === undefined ? undefined : spawnedWindowInstanceIdV1(spawned.id, guestActiveWindowId),
      );
      const contributions = await publishContributions({ pluginId: spawned.pluginId, instanceId: spawned.instanceId, app, viewState: spawnedProgramViewStateV1(viewState, app, workspace.activeModeId) }, sessionProgramsV1(loadedPlugins, spawned.pluginId), true);
      if (contributions.status === "retired") return;
      if (contributions.status === "failed") console.error(`[os-shell] contributions push into spawned "${spawned.pluginId}" #${spawned.instanceId} failed: ${contributions.reason}`);
      if (!seedIsCurrent()) return;
      const request = buildUiRefreshRequest({ kind: "full" }, windowKinds, panelTabLeaves, fullViewState, cache);
      if (request) {
        const response = await plugin.refreshUi(spawned.instanceId, request);
        if (!seedIsCurrent()) return;
        applyUiRefreshResponseToCache(cache, response);
      }
      const uiByWindowId = Object.fromEntries(windowKinds.map((kind) => [spawnedWindowInstanceIdV1(spawned.id, kind.id), (cache.get(`window:${kind.id}`)?.value as BuiltNode | undefined) ?? pendingWindowUiNode()] as const));
      const spawnedKeyed = <T,>(byGuestWindowId: Readonly<Record<string, T>>): Readonly<Record<string, T>> =>
        Object.fromEntries(Object.entries(byGuestWindowId).map(([windowId, value]) => [spawnedWindowInstanceIdV1(spawned.id, windowId), value] as const));
      const dynamicEngagements = spawnedKeyed((cache.get("engagements")?.value as Readonly<Record<string, WindowEngagement>> | undefined) ?? {});
      const dynamicMeasures = spawnedKeyed((cache.get("measures")?.value as Readonly<Record<string, readonly WindowMeasure[]>> | undefined) ?? {});
      publishBuiltNodesV1(builtNodeStoreCacheRef.current, Object.entries(uiByWindowId).map(([windowId, node]) => [`spawned:${windowId}`, node] as const));
      dispatch({ type: "SET_SPAWNED_WINDOW_ACTIVITY", value: (current) => mergeRecordPreservingIdentity(current, Object.entries(uiByWindowId).map(([windowId, node]) => [windowId, node.activity] as const)) });
      dispatch({ type: "SET_SPAWNED_WINDOW_ENGAGEMENTS", value: (current) => mergeRecordPreservingIdentity(current, Object.entries(dynamicEngagements)) });
      dispatch({ type: "SET_SPAWNED_WINDOW_MEASURES", value: (current) => mergeRecordPreservingIdentity(current, Object.entries(dynamicMeasures)) });
      const panelBodies = programKeyedEntriesV1(
        spawned.id,
        Object.fromEntries(panelTabLeaves.filter((tab) => tab.bodyKey).map((tab) => [panelTabKindId(tab.kind), cache.get(`panel:${panelTabKindId(tab.kind)}`)?.value as BuiltNode | undefined] as const)),
      );
      const panelStores = publishPanelBodiesV1(builtNodeStoreCacheRef.current, Object.entries(panelBodies));
      dispatch({ type: "SET_PANEL_BODY_STORE_BY_KEY", value: (current) => mergeRecordPreservingIdentity(current, withProgramEntriesV1(current, spawned.id, spawnedIdsRef.current, panelStores)) });
      const toolMeasures = programKeyedEntriesV1(spawned.id, (cache.get("tools")?.value as Readonly<Record<string, readonly WindowMeasure[]>> | undefined) ?? {});
      dispatch({ type: "SET_TOOL_MEASURES_BY_TOOL_ID", value: (current) => mergeRecordPreservingIdentity(current, withProgramEntriesV1(current, spawned.id, spawnedIdsRef.current, Object.entries(toolMeasures))) });
      const refreshed = refreshedInstanceByProgramRef.current;
      for (const programId of [...refreshed.keys()]) if (!spawnedIdsRef.current.includes(programId)) refreshed.delete(programId);
      ledger.retire(spawnedIdsRef.current);
      const replacedInstanceId = refreshed.get(spawned.id);
      refreshed.set(spawned.id, spawned.instanceId);
      if (replacedInstanceId !== undefined && replacedInstanceId !== spawned.instanceId) dispatch({ type: "PROGRAM_INSTANCE_REPLACED", programId: spawned.id, replacedInstanceId, liveWindowIds: Object.keys(uiByWindowId) });
    },
    [injectActiveUtility, publishContributions, uiLocale, uiTerminology],
  );
  const refreshSpawnedUiPassRef = useRef(refreshSpawnedUiPass);
  refreshSpawnedUiPassRef.current = refreshSpawnedUiPass;
  const refreshSpawnedUi = useCallback(
    (spawned: SpawnedAppEntry, viewState: ViewModel, scopeArg: UiDirtyScope = { kind: "full" }): Promise<void> => {
      if (scopeArg.kind === "none") return Promise.resolve();
      return coalesceSpawnedRefreshV1(spawnedRefreshSlotsRef.current, spawned, viewState, (owner, view) => refreshSpawnedUiPassRef.current(owner, view));
    },
    [],
  );

  const sessionTripleKey = session ? `${session.pluginId}:${session.app.id}:${session.instanceId}` : null;
  const sessionHumanKey = `${identity?.userId ?? ""}:${identity?.displayName ?? ""}`;
  useEffect(() => {
    const current = sessionRef.current;
    if (!current) return;
    void refreshUi(current).catch((renderError) => reportRefreshFault(current.pluginId, renderError));
  }, [refreshUi, reportRefreshFault, sessionTripleKey]);

  useEffect(() => {
    if (!hostMode || !session) {
      dispatch({ type: "SET_SPAWNED_WINDOW_ACTIVITY", value: {} });
      dispatch({ type: "SET_SPAWNED_WINDOW_ENGAGEMENTS", value: {} });
      dispatch({ type: "SET_SPAWNED_WINDOW_MEASURES", value: {} });
      return;
    }
    const activeSpawned = panel?.spawnedApps.find((entry) => entry.id === panel.activeSpawnedId);
    if (!activeSpawned) {
      dispatch({ type: "SET_SPAWNED_WINDOW_ACTIVITY", value: {} });
      dispatch({ type: "SET_SPAWNED_WINDOW_ENGAGEMENTS", value: {} });
      dispatch({ type: "SET_SPAWNED_WINDOW_MEASURES", value: {} });
      return;
    }
    void refreshSpawnedUi(activeSpawned, session.viewState).catch((renderError) => {
      const fault = liveInstanceWindowFaultV1(renderError, pluginSupervisorByIdRef.current[activeSpawned.pluginId], isPluginInstanceRetiredV1);
      if (fault !== null) dispatch({ type: "SET_SPAWNED_WINDOW_ACTIVITY", value: {}, fault });
    });
  }, [panel, refreshSpawnedUi, refreshSpawnedUiPass, session, hostMode, scopedLayoutKey]);

  /** 🪟️ The session layout the shell was showing when a spawned program took the canvas — restored
   * verbatim when focus comes back, so opening a foreign editor and closing it again does not cost
   * the user the arrangement they built. */
  const sessionLayoutBeforeSpawnRef = useRef<{ readonly layout: WindowLayoutNode | null; readonly activeWindowId: string | null } | null>(null);
  const focusedProgramKey = focusedProgramKeyV1(focusedProgram);
  const documentTransfer = () => core.documentTransferRef.current;
  const seededFocusedProgramKeyRef = useRef<string>("");
  return { session, spawnedWorkspacesRef, focusedProgram, seededFocusedProgramKeyRef, focusedProgramKey, activeToolIdRef, writeToolRegister, focusedSpawnedId, focusedApp, sessionLayoutBeforeSpawnRef, shellLayout, activeWindowIdRef, appLabelsOverlay, uiTerminology, uiLocale, dispatch, scope, loadedPluginsRef, openDocumentSessionsRef, closeDocumentRef, documentAttachmentLanesRef, identity, sessionRef, shellSessionLaneRef, refreshUi, reportRefreshFault, establishPrimaryWithShardRetry, pluginSupervisorByIdRef, sessionHumanKey, hostMode, hostApp, setSurfaceSwitchBusy, sessionSwitchGateRef, loadedPlugins, sessionWorkRef, sealedInstancesRef, openDocumentRef, extraWindowInstancesRef, extraWindowCounterRef, landingAppId, rememberOpenSpaceId, openInstanceIdRef, showTransientNoticeRef, documentServices, documentServiceInventoryRef, backboneWorkerRef, inferencePortOwnerRef, inferencePortOpeningRef, verifiedSessionAuthorityRef, identityRef, retiredSessionDocumentOwnersRef, inferencePortEpochRef, ensureBackboneWorker, inferencePortAuthorityRef, browserActorUiByRuntimeKeyRef, shellStateRef, applyHistoryPatch, applyLeftoverInteractionView, leftoverReplaceRefreshBodiesV1, refreshSpawnedUi, documentTransfer };
}
