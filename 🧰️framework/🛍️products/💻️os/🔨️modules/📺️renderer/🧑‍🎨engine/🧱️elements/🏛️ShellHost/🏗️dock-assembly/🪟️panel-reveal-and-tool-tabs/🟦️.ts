/** 🪟️ The panel active paths, the history tab and override tab reveals, the time travel reveal and the tool tab selection effects. */
import { useEffect, useMemo, useRef } from "../../../⚛️react-port/🟦️.ts";
import { historyRefreshOwnerV1, type HistoryOwner } from "./🧾️history-owner.ts";
import { FRAMEWORK_PANEL_TAB_HISTORY_ID, FRAMEWORK_PANEL_TAB_INSPECTION_ID, FRAMEWORK_PANEL_TAB_TOOL_RUN_ID, SET_ACTIVE_TOOL_ACTION_ID } from "@semio-tech/framework";
import { focusedProgramKeyV1, spawnedIdOfWindowInstanceV1, spawnedWindowKindOfInstanceV1 } from "../../🪟️spawned-program/🟦️.ts";
import { type Anchor, ANCHORS, findPanelTabInDock, findPanelTabPath, panelFitV1, panelTabChildren, reconcileActivePath } from "@semio-tech/ui-react";
import { leftoverWorldSelectionOverlayV1 } from "../../../🌐️World3dHost/🔗️instance-selection/🟦️.ts";
import { FRAMEWORK_CATEGORY_DISPLAY_ID, FRAMEWORK_CATEGORY_TOOL_ID } from "../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { flattenPanelTabLeaves } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { programArmedToolRevealV1, reconcileToolTabSelection, toolIdFromPanelTabId, type ToolTabSelection } from "../../../🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import { toolRunPanelReveal, toolRunsRevealPanelV1 } from "../../../🛠️ShellHelpers/⏯️tool-run-panel/🟦️.ts";
import { useTimeTravelRevealV1 } from "../../../🛠️ShellHelpers/⏪️time-travel/🟦️.tsx";
import { FRAMEWORK_SETTINGS_PANEL_ID } from "../../../📌️ChromePanels/🆔️panel-ids/🟦️.ts";
import { leftoverInspectionRefreshScope, leftoverInspectionPanelHash } from "../../../🔌️PluginRuntime/🟦️.tsx";
import { sessionWindowInstances } from "../../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { spawnedWindowInstanceIdV1 } from "../../🪟️spawned-program/🟦️.ts";
import { agentModeTargetV1, createAgentArtifactRouteV1 } from "../../🌉️agent-artifact-route/🟦️.ts";
import type { ShellCoreAfterCommandBar } from "../../🔎️command-bar/🟦️.tsx";
import type { useDockModel } from "../🧱️dock-model-and-persistence/🟦️.ts";
import type { useOverrideAnchorsAndIntroductionIds } from "../🎓️override-anchors-and-introduction/🟦️.ts";

/**
 * 🗺 Derives the panel active paths and reveals the history tab, studio override and tool run panels.
 */
export function usePanelPathsAndOverrideReveals({ dock, panels, session, refreshHistorySnapshot, focusedProgram, hostOverrideTabId, studioOverrideAnchor, mobile, mobilePanelPath, mobilePanelTabs, dispatch, toolRunPanelNode, focusedTimeTravel, scope }: Pick<ReturnType<typeof useDockModel>, "dock" | "panels" | "session" | "refreshHistorySnapshot" | "focusedProgram" | "mobile" | "mobilePanelPath" | "mobilePanelTabs" | "dispatch" | "toolRunPanelNode" | "focusedTimeTravel" | "scope"> & Pick<ReturnType<typeof useOverrideAnchorsAndIntroductionIds>, "hostOverrideTabId" | "studioOverrideAnchor">) {
  /** 🧭️ Progressive reveal means a stored path can legitimately end at a branch (or be empty) — this is now a plain per-anchor truncation-validate, no override reassertion (see the write-through effects below). */
  const panelActivePaths = useMemo((): Record<Anchor, readonly string[]> => {
    const result = {} as Record<Anchor, readonly string[]>;
    for (const anchor of ANCHORS) result[anchor] = reconcileActivePath(dock.anchors[anchor], panels[anchor].path, panelTabChildren);
    return result;
  }, [panels, dock]);

  const historyOwnerRef = useRef<HistoryOwner | null>(null);
  useEffect(() => {
    const historyOpen = Object.values(panelActivePaths).some((path) => path.includes(FRAMEWORK_PANEL_TAB_HISTORY_ID));
    const owner = session ? focusedProgram ?? { pluginId: session.pluginId, instanceId: session.instanceId } : null;
    const next = historyRefreshOwnerV1(historyOwnerRef.current, historyOpen, owner);
    historyOwnerRef.current = next.owner;
    if (next.refresh && next.owner) void refreshHistorySnapshot(next.owner);
  }, [focusedProgram, panelActivePaths, refreshHistorySnapshot, session]);

  /**
   * 🧭️ Generalizes the old `leftPanelActivePath`/`rightPanelActivePath` studio/plugin "snap to the active panel
   * tab" overrides across all eight anchors. Write-through rather than read-time: each override dispatches
   * `SET_PANEL_PATH` only when its target tab id actually changes, so a user's own collapse/navigation
   * afterward sticks instead of being reasserted on every render (progressive reveal made read-time reassertion
   * fight the user's own collapses). Studio wins over details when both would touch the same anchor.
   **/
  const lastStudioOverrideTabIdRef = useRef<string | undefined>(undefined);
  useEffect(() => {
    if (!hostOverrideTabId || !studioOverrideAnchor) {
      lastStudioOverrideTabIdRef.current = undefined;
      return;
    }
    if (lastStudioOverrideTabIdRef.current === hostOverrideTabId) return;
    lastStudioOverrideTabIdRef.current = hostOverrideTabId;
    if (mobile) {
      if (mobilePanelPath[0] === FRAMEWORK_CATEGORY_DISPLAY_ID) return;
      const resolved = findPanelTabPath(mobilePanelTabs, hostOverrideTabId);
      if (resolved) dispatch({ type: "SET_MOBILE_PANEL_PATH", value: resolved });
      return;
    }
    if (panels[studioOverrideAnchor].path[0] === FRAMEWORK_CATEGORY_DISPLAY_ID) return;
    const resolved = findPanelTabPath(dock.anchors[studioOverrideAnchor], hostOverrideTabId);
    if (resolved) dispatch({ type: "SET_PANEL_PATH", anchor: studioOverrideAnchor, value: resolved });
  }, [hostOverrideTabId, studioOverrideAnchor, dock, panels, mobile, mobilePanelTabs, mobilePanelPath]);

  const toolRunPanelRunsRef = useRef<ReadonlySet<bigint>>(new Set());
  useEffect(() => {
    const { runs, added } = toolRunPanelReveal(toolRunPanelRunsRef.current, toolRunPanelNode);
    toolRunPanelRunsRef.current = runs;
    if (added.length === 0 || !toolRunsRevealPanelV1(session?.app.tools)) return;
    const located = findPanelTabInDock(dock, FRAMEWORK_PANEL_TAB_TOOL_RUN_ID);
    if (!located) return;
    const resolved = findPanelTabPath(dock.anchors[located.anchor], FRAMEWORK_PANEL_TAB_TOOL_RUN_ID);
    if (resolved) dispatch({ type: "SET_PANEL_PATH", anchor: located.anchor, value: resolved });
    dispatch({ type: "SET_PANEL_VISIBLE", anchor: located.anchor, value: true });
  }, [toolRunPanelNode, dock, session?.app.tools]);

  useTimeTravelRevealV1(focusedTimeTravel, { mobile, dock, mobilePanelTabs, dispatch, root: scope.rootRef.current });

  return { panelActivePaths };
}

/** 🔍️ Whether a selection opens the inspection panel: only while nothing was ever shown at its place, so that closing it, or working in another panel there, holds. */
export function inspectionRevealsV1(shownPath: readonly string[]): boolean {
  return shownPath.length === 0;
}

/**
 * 🛠 Selects, activates and reveals the tool tabs and the focused panel and details override tabs.
 *
 * 🗿️ Fills {@link agentArtifactRouteRef}: this is the LIVE artifact route — an MCP client's
 * `action_prepare`/`action_invoke`/`history_undo`/`transaction_*` executing against the plugin
 * instance the human is looking at, instead of against the gateway's own headless interpreter on
 * a different `--folder` workspace (`📓️r2…` §12 finding 1).
 *
 * Three laws make it the human's edit and not a side channel:
 * 1. **One dispatch lane.** A mutation leaves through `onActionRef.current`, the shell's ONE input
 *    funnel — the same call the palette, the keybindings and the app's own buttons make. It mints
 *    an input-ledger entry, obeys the active-window rules and settles with a typed outcome, so an
 *    agent can never bypass a gate the UI respects.
 * 2. **The agent is its own actor.** `provenance.origin = "agent"` rides along, so the edit is
 *    attributable in the human's history rather than looking like something they did.
 * 3. **The commit is where the mutation happens.** The gateway's protocol is
 *    `ReadHistory → PureCommand → TransactionPrepare → TransactionCommit`; the shell has no
 *    "compute the ops but do not apply them" seam, so `pureCommand` returns a DEFERRED plan and
 *    `transactionCommit` is the one leg that dispatches. A rollback therefore really does leave
 *    the document untouched, which is the property the two-phase shape exists to give.
 */
export function useToolTabSelectionEffects({ scope: shellScope, focusedApp, focusedProgram, extraWindowInstancesRef, spawnedWorkspacesRef, mountedWindowIdsRef, agentDeferredPlansRef, agentArtifactRouteRef, sessionRef, spawnedAppsRef, loadedPluginsRef, onActionRef, activeWindowIdRef, leftoverInspectionIdsRef, leftoverInspectionEpoch, dock, panels, dispatch, uiRefreshCacheRef, refreshUi, reportRefreshFault, activeWindowId, spawnedIdsRef, detailsOverrideTabId, detailsOverrideAnchor, studioOverrideAnchor, mobile, mobilePanelPath, mobilePanelTabs, panelActivePaths, activeToolId, onActionStable, toolGeneration, resolvedTargetViewState, applyModeChange }: Pick<ReturnType<typeof useDockModel>, "spawnedWorkspacesRef" | "mountedWindowIdsRef" | "agentDeferredPlansRef" | "agentArtifactRouteRef" | "sessionRef" | "spawnedAppsRef" | "loadedPluginsRef" | "onActionRef" | "activeWindowIdRef" | "leftoverInspectionIdsRef" | "leftoverInspectionEpoch" | "dock" | "panels" | "dispatch" | "uiRefreshCacheRef" | "refreshUi" | "reportRefreshFault" | "activeWindowId" | "spawnedIdsRef" | "mobile" | "mobilePanelPath" | "mobilePanelTabs" | "activeToolId" | "onActionStable" | "toolGeneration"> & Pick<ReturnType<typeof useOverrideAnchorsAndIntroductionIds>, "detailsOverrideTabId" | "detailsOverrideAnchor" | "studioOverrideAnchor"> & Pick<ReturnType<typeof usePanelPathsAndOverrideReveals>, "panelActivePaths"> & Pick<ShellCoreAfterCommandBar, "scope" | "focusedApp" | "focusedProgram" | "extraWindowInstancesRef" | "resolvedTargetViewState" | "applyModeChange">) {
  const agentViewPortsRef = useRef({ resolvedTargetViewState, applyModeChange });
  agentViewPortsRef.current = { resolvedTargetViewState, applyModeChange };
  useEffect(() => {
    const targetSessionOf = (instanceId: number) => {
      const primary = sessionRef.current;
      if (!primary) return null;
      if (primary.instanceId === instanceId) return primary;
      const spawned = spawnedAppsRef.current.find(entry => entry.instanceId === instanceId);
      const app = spawned ? loadedPluginsRef.current.find(entry => entry.handle.pluginId === spawned.pluginId)?.manifest.apps.find(candidate => candidate.id === spawned.appId) : undefined;
      return spawned && app ? { ...primary, pluginId: spawned.pluginId, instanceId, app } : null;
    };
    agentArtifactRouteRef.current = createAgentArtifactRouteV1({ agentDeferredPlansRef, sessionRef, spawnedAppsRef, loadedPluginsRef, onActionRef, activeWindowIdRef, viewStateOf: instanceId => {
      const target = targetSessionOf(instanceId);
      return target ? agentViewPortsRef.current.resolvedTargetViewState(target, true) : null;
    }, changeMode: (instanceId, modeId) => {
      const target = agentModeTargetV1(sessionRef.current?.instanceId, spawnedAppsRef.current, instanceId, targetSessionOf(instanceId)?.app.modes.map(mode => mode.id) ?? [], modeId);
      if (!target) return false;
      agentViewPortsRef.current.applyModeChange(modeId, target.spawnedId);
      return true;
    }, ownsWindow: (instanceId, pluginId, windowId, windowKindId) => {
      if (!mountedWindowIdsRef.current.has(windowId)) return false;
      const primary = sessionRef.current;
      if (primary && String(primary.instanceId) === instanceId && primary.pluginId === pluginId) return sessionWindowInstances(primary.app, extraWindowInstancesRef.current).some(window => window.id === windowId && (windowKindId === undefined || window.windowKindId === windowKindId));
      const spawned = spawnedAppsRef.current.find(entry => String(entry.instanceId) === instanceId && entry.pluginId === pluginId);
      return !!spawned && (spawnedWorkspacesRef.current.read(spawned)?.windows ?? []).some(window => spawnedWindowInstanceIdV1(spawned.id, window.id) === windowId && (windowKindId === undefined || window.windowKindId === windowKindId));
    } });
  }, []);

  useEffect(() => {
    const leftoverIds = leftoverInspectionIdsRef.current.length > 0 ? leftoverInspectionIdsRef.current : leftoverWorldSelectionOverlayV1(shellScope.rootRef)?.ids ?? [];
    if (leftoverInspectionEpoch === 0 || leftoverIds.length === 0) return;
    const located = findPanelTabInDock(dock, FRAMEWORK_PANEL_TAB_INSPECTION_ID);
    if (located) {
      const resolved = findPanelTabPath(dock.anchors[located.anchor], FRAMEWORK_PANEL_TAB_INSPECTION_ID);
      const current = panels[located.anchor]?.path ?? [];
      if (resolved && inspectionRevealsV1(current)) {
        dispatch({ type: "SET_PANEL_PATH", anchor: located.anchor, value: resolved });
        dispatch({ type: "SET_PANEL_VISIBLE", anchor: located.anchor, value: true });
      }
    }
    const inspectionCacheKey = `panel:${FRAMEWORK_PANEL_TAB_INSPECTION_ID}`;
    const cachedInspection = uiRefreshCacheRef.current.get(inspectionCacheKey);
    const inspectionHash = leftoverInspectionPanelHash(leftoverIds, cachedInspection?.hash);
    if (inspectionHash === undefined) {
      uiRefreshCacheRef.current.delete(inspectionCacheKey);
      for (const key of [...uiRefreshCacheRef.current.keys()]) {
        if (key.includes("inspection") || key.includes("inspector")) uiRefreshCacheRef.current.delete(key);
      }
    }
    const scope = leftoverInspectionRefreshScope(leftoverIds);
    const currentSession = sessionRef.current;
    if (scope && currentSession) {
      let cancelled = false;
      const timer = window.setTimeout(() => {
        if (cancelled) return;
        void refreshUi(currentSession, scope, undefined, true).catch((error: unknown) => reportRefreshFault(currentSession.pluginId, error));
      }, 250);
      return () => {
        cancelled = true;
        window.clearTimeout(timer);
      };
    }
  }, [leftoverInspectionEpoch, refreshUi]);

  const lastFocusedPanelWindowIdRef = useRef<string | null>(null);
  useEffect(() => {
    if (lastFocusedPanelWindowIdRef.current === activeWindowId) return;
    lastFocusedPanelWindowIdRef.current = activeWindowId;
    const currentSession = sessionRef.current;
    if (!currentSession) return;
    if (activeWindowId && spawnedIdOfWindowInstanceV1(activeWindowId, spawnedIdsRef.current) !== null) return;
    const panelBodies = flattenPanelTabLeaves(currentSession.app.panelTabs)
      .map((tab) => tab.bodyKey)
      .filter((bodyKey): bodyKey is string => Boolean(bodyKey));
    const tools = (currentSession.app.tools?.length ?? 0) > 0;
    if (panelBodies.length === 0 && !tools) return;
    void refreshUi(currentSession, { kind: "partial", panelBodies, ...(tools ? { tools } : {}) }).catch((error: unknown) => reportRefreshFault(currentSession.pluginId, error));
  }, [activeWindowId, refreshUi]);

  const lastDetailsOverrideTabIdRef = useRef<string | undefined>(undefined);
  useEffect(() => {
    if (!detailsOverrideTabId || !detailsOverrideAnchor) {
      lastDetailsOverrideTabIdRef.current = undefined;
      return;
    }
    if (lastDetailsOverrideTabIdRef.current === detailsOverrideTabId) return;
    lastDetailsOverrideTabIdRef.current = detailsOverrideTabId;
    if (detailsOverrideAnchor === studioOverrideAnchor) return;
    if (mobile) {
      if (mobilePanelPath[0] === FRAMEWORK_SETTINGS_PANEL_ID) return;
      const resolved = findPanelTabPath(mobilePanelTabs, detailsOverrideTabId);
      if (resolved) dispatch({ type: "SET_MOBILE_PANEL_PATH", value: resolved });
      return;
    }
    if (panels[detailsOverrideAnchor].path[0] === FRAMEWORK_SETTINGS_PANEL_ID) return;
    const resolved = findPanelTabPath(dock.anchors[detailsOverrideAnchor], detailsOverrideTabId);
    if (resolved) dispatch({ type: "SET_PANEL_PATH", anchor: detailsOverrideAnchor, value: resolved });
  }, [detailsOverrideTabId, detailsOverrideAnchor, studioOverrideAnchor, dock, panels, mobile, mobilePanelTabs, mobilePanelPath]);

  /**
   * 🛠️ Single owner of "the selected `tool.<id>` leaf tab IS the active tool" (see
   * {@link reconcileToolTabSelection}). Every route into the Tool category's path lands here — a user
   * press, a `DockUiStateStore` arrangement restored on boot, an introduction step, a program
   * `setActiveTool` effect, a utility claiming the pointer — so the tab and the tool can never disagree,
   * and the very first press on a restored `tool.fill` leaf arms Fill instead of reading as a re-press.
   * Reconciliation pauses while another category is open. An app change first adopts the new
   * register so the shared dock path and any pending press from the previous app cannot arm it.
   */
  const toolTabProgramKey = focusedProgramKeyV1(focusedProgram);
  const previousToolTabProgramKeyRef = useRef<string | null>(null);
  const toolTabSelectionRef = useRef<ToolTabSelection | null>(null);
  const pendingToolActivateRef = useRef<string | null | undefined>(undefined);
  const revealedToolIdRef = useRef<string | null>(null);
  useEffect(() => {
    if (!focusedApp) return;
    const toolAnchor = findPanelTabInDock(dock, FRAMEWORK_CATEGORY_TOOL_ID)?.anchor ?? "bottom-middle";
    const toolCategoryTabs = mobile ? mobilePanelTabs : dock.anchors[toolAnchor];
    const branchPath = findPanelTabPath(toolCategoryTabs, FRAMEWORK_CATEGORY_TOOL_ID);
    if (!branchPath) return;
    const previousProgramKey = previousToolTabProgramKeyRef.current;
    const programChanged = previousProgramKey !== null && previousProgramKey !== toolTabProgramKey;
    previousToolTabProgramKeyRef.current = toolTabProgramKey;
    if (programChanged) {
      pendingToolActivateRef.current = undefined;
      revealedToolIdRef.current = null;
      toolTabSelectionRef.current = { toolId: activeToolId, selected: activeToolId };
    }
    const path = mobile ? mobilePanelPath : panelActivePaths[toolAnchor];
    const toolCategoryActive = !branchPath.some((segment, index) => path[index] !== segment);
    if (programArmedToolRevealV1(revealedToolIdRef.current, activeToolId, toolCategoryActive)) {
      revealedToolIdRef.current = activeToolId;
      const value = findPanelTabPath(toolCategoryTabs, `tool.${activeToolId}`) ?? branchPath;
      dispatch(mobile ? { type: "SET_MOBILE_PANEL_PATH", value } : { type: "SET_PANEL_PATH", anchor: toolAnchor, value });
      const compact = !mobile && typeof window !== "undefined" && panelFitV1(window.innerWidth, 300).collapsed;
      if (!compact) dispatch(mobile ? { type: "SET_MOBILE_PANEL_VISIBLE", value: true } : { type: "SET_PANEL_VISIBLE", anchor: toolAnchor, value: true });
      return;
    }
    if (!toolCategoryActive) return;
    revealedToolIdRef.current = activeToolId;
    const selectedToolId = toolIdFromPanelTabId(path[path.length - 1]);
    if (pendingToolActivateRef.current !== undefined) {
      const pending = pendingToolActivateRef.current;
      if ((pending ?? "") === (activeToolId ?? "")) {
        pendingToolActivateRef.current = undefined;
      } else if (selectedToolId === pending) {
        return;
      } else {
        pendingToolActivateRef.current = undefined;
      }
    }
    const { next, effect } = programChanged
      ? { next: { toolId: activeToolId, selected: activeToolId }, effect: { kind: selectedToolId === activeToolId ? "idle" : "select" } as const }
      : reconcileToolTabSelection(toolTabSelectionRef.current, activeToolId, selectedToolId);
    toolTabSelectionRef.current = next;
    if (effect.kind === "activate") {
      pendingToolActivateRef.current = effect.toolId;
      void onActionStable({ controllerId: focusedApp.controllerId, action: SET_ACTIVE_TOOL_ACTION_ID, args: { toolId: effect.toolId ?? "", expectedGeneration: toolGeneration() } });
      return;
    }
    if (effect.kind === "select") {
      const value = (activeToolId ? findPanelTabPath(toolCategoryTabs, `tool.${activeToolId}`) : undefined) ?? branchPath;
      dispatch(mobile ? { type: "SET_MOBILE_PANEL_PATH", value } : { type: "SET_PANEL_PATH", anchor: toolAnchor, value });
    }
  }, [activeToolId, dock, mobile, mobilePanelPath, mobilePanelTabs, onActionStable, panelActivePaths, focusedApp, toolGeneration, toolTabProgramKey]);
}
