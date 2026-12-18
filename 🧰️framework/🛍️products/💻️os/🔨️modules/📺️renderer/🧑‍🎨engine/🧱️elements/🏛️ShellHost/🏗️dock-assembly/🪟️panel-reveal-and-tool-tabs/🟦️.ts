/** 🪟️ The panel active paths, the history tab and override tab reveals, the time travel reveal and the tool tab selection effects. */
import { useEffect, useMemo, useRef } from "../../../⚛️react-port/🟦️.ts";
import { historyRefreshOwnerV1, type HistoryOwner } from "./🧾️history-owner.ts";
import { agentPanelPathMatchesV1 } from "./🧭️agent-panel-path.ts";
import { FRAMEWORK_PANEL_TAB_HISTORY_ID, FRAMEWORK_PANEL_TAB_INSPECTION_ID, FRAMEWORK_PANEL_TAB_TOOL_RUN_ID, SET_ACTIVE_TOOL_ACTION_ID } from "@semio-tech/framework";
import { spawnedIdOfWindowInstanceV1, spawnedWindowKindOfInstanceV1 } from "../../🪟️spawned-program/🟦️.ts";
import { type Anchor, ANCHORS, findPanelTabInDock, findPanelTabPath, panelFitV1, panelTabChildren, reconcileActivePath } from "@semio-tech/ui-react";
import { leftoverWorldSelectionOverlayV1 } from "../../../🌐️World3dHost/🔗️instance-selection/🟦️.ts";
import { FRAMEWORK_CATEGORY_DISPLAY_ID, FRAMEWORK_CATEGORY_TOOL_ID } from "../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { flattenPanelTabLeaves } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { programArmedToolRevealV1, reconcileToolTabSelection, toolIdFromPanelTabId, type ToolTabSelection } from "../../../🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import { toolRunPanelReveal } from "../../../🛠️ShellHelpers/⏯️tool-run-panel/🟦️.ts";
import { useTimeTravelRevealV1 } from "../../../🛠️ShellHelpers/⏪️time-travel/🟦️.tsx";
import { FRAMEWORK_SETTINGS_PANEL_ID } from "../../../📌️ChromePanels/🆔️panel-ids/🟦️.ts";
import { leftoverInspectionRefreshScope, leftoverInspectionPanelHash } from "../../../🔌️PluginRuntime/🟦️.tsx";
import { sessionWindowInstances } from "../../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { spawnedWindowInstanceIdV1 } from "../../🪟️spawned-program/🟦️.ts";
import { createAgentArtifactRouteV1 } from "../../🌉️agent-artifact-route/🟦️.ts";
import type { ShellCommand } from "@semio-tech/framework/shell";
import { planAgentOpenDialogV1 } from "../../🗨️agent-dialog-open/🟦️.ts";
import { focusWindowBodyV1 } from "../../🎯️focus-window/🟦️.ts";
import type { ShellCoreAfterCommandBar } from "../../🔎️command-bar/🟦️.tsx";
import type { useDockModel } from "../🧱️dock-model-and-persistence/🟦️.ts";
import type { useOverrideAnchorsAndIntroductionIds } from "../🎓️override-anchors-and-introduction/🟦️.ts";

/**
 * 🗺 Derives the panel active paths and reveals the history tab, studio override and tool run panels.
 *
 * 🤖️ Fills {@link applyAgentShellCommandRef}: the MCP gateway's `ui_reveal`/`ui_focus` reach this
 * host as SSOT `ShellCommand`s, and this is where they stop being a mirror update and become the
 * real chrome moving. The requested path and anchor must identify an existing dock tab.
 */
export function usePanelPathsAndOverrideReveals({ dock, panels, session, refreshHistorySnapshot, focusedProgram, hostOverrideTabId, studioOverrideAnchor, mobile, mobilePanelPath, mobilePanelTabs, dispatch, toolRunPanelNode, focusedTimeTravel, scope, applyAgentShellCommandRef, captureDialogOrigin, makeOwnedDialog, liveDialogRef, sessionRef, mountedWindowIdsRef, spawnedIdsRef, spawnedAppsRef, spawnedWorkspacesRef }: Pick<ReturnType<typeof useDockModel>, "dock" | "panels" | "session" | "refreshHistorySnapshot" | "focusedProgram" | "mobile" | "mobilePanelPath" | "mobilePanelTabs" | "dispatch" | "toolRunPanelNode" | "focusedTimeTravel" | "scope" | "applyAgentShellCommandRef" | "captureDialogOrigin" | "makeOwnedDialog" | "liveDialogRef" | "sessionRef" | "mountedWindowIdsRef" | "spawnedIdsRef" | "spawnedAppsRef" | "spawnedWorkspacesRef"> & Pick<ReturnType<typeof useOverrideAnchorsAndIntroductionIds>, "hostOverrideTabId" | "studioOverrideAnchor">) {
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
    if (added.length === 0) return;
    const located = findPanelTabInDock(dock, FRAMEWORK_PANEL_TAB_TOOL_RUN_ID);
    if (!located) return;
    const resolved = findPanelTabPath(dock.anchors[located.anchor], FRAMEWORK_PANEL_TAB_TOOL_RUN_ID);
    if (resolved) dispatch({ type: "SET_PANEL_PATH", anchor: located.anchor, value: resolved });
    dispatch({ type: "SET_PANEL_VISIBLE", anchor: located.anchor, value: true });
  }, [toolRunPanelNode, dock]);

  useTimeTravelRevealV1(focusedTimeTravel, { mobile, dock, mobilePanelTabs, dispatch, root: scope.rootRef.current });

  useEffect(() => {
    applyAgentShellCommandRef.current = {
      admit: (command: ShellCommand): string | null => {
        if (command.type === "focusWindow" && command.windowId !== null) {
          if (!mountedWindowIdsRef.current.has(command.windowId)) return "Window not found";
          const owner = spawnedIdOfWindowInstanceV1(command.windowId, spawnedIdsRef.current);
          if (owner !== null) {
            const entry = spawnedAppsRef.current.find((item) => item.id === owner);
            const workspace = entry ? spawnedWorkspacesRef.current.read(entry) : undefined;
            const guest = spawnedWindowKindOfInstanceV1(command.windowId, spawnedIdsRef.current);
            if (!workspace || !workspace.windows.some((item) => item.id === guest)) return "Window not found";
          }
        }
        if (command.type === "setPanelPath") {
          const tabId = command.path.at(-1);
          const located = tabId ? findPanelTabInDock(dock, tabId) : undefined;
          if (!located) return "Panel path not found";
          const resolved = findPanelTabPath(dock.anchors[located.anchor], tabId!);
          if (!agentPanelPathMatchesV1(command.anchor, located.anchor, command.path, resolved)) return "Panel path not found";
          if (mobile) {
            const mobilePath = findPanelTabPath(mobilePanelTabs, tabId!);
            if (!mobilePath) return "Panel path not found";
          }
        }
        if (command.type !== "openDialog") return null;
        const plan = planAgentOpenDialogV1(sessionRef.current, command);
        return plan.ok ? null : plan.fault;
      },
      apply: (command: ShellCommand): void => {
        if (command.type === "focusWindow") {
          if (command.windowId !== null) {
            const owner = spawnedIdOfWindowInstanceV1(command.windowId, spawnedIdsRef.current);
            const entry = owner === null ? undefined : spawnedAppsRef.current.find((item) => item.id === owner);
            const workspace = entry ? spawnedWorkspacesRef.current.read(entry) : undefined;
            const guest = spawnedWindowKindOfInstanceV1(command.windowId, spawnedIdsRef.current);
            if (owner !== null) {
              if (!entry || !workspace || !guest || !workspace.windows.some((item) => item.id === guest)) return;
              spawnedWorkspacesRef.current.replace(entry, workspace.generation, workspace.layout, guest, workspace.nextWindowOrdinal);
            }
          }
          dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: command.windowId });
          if (command.windowId !== null) void focusWindowBodyV1(command.windowId);
          return;
        }
        if (command.type === "openDialog") {
          const session = sessionRef.current;
          const plan = planAgentOpenDialogV1(session, command);
          const value = plan.ok ? makeOwnedDialog(plan.dialogId, captureDialogOrigin(session), plan.seedArgs) : null;
          if (value === null) return;
          liveDialogRef.current = value;
          dispatch({ type: "SET_DIALOG", value });
          return;
        }
        if (command.type !== "setPanelPath") return;
        const tabId = command.path[command.path.length - 1];
        if (!tabId) return;
        const located = findPanelTabInDock(dock, tabId);
        if (!located) return;
        const resolved = findPanelTabPath(dock.anchors[located.anchor], tabId);
        if (!resolved) return;
        if (mobile) {
          const mobilePath = findPanelTabPath(mobilePanelTabs, tabId);
          if (!mobilePath) return;
          dispatch({ type: "SET_MOBILE_PANEL_PATH", value: mobilePath });
          dispatch({ type: "SET_MOBILE_PANEL_VISIBLE", value: true });
        } else {
          dispatch({ type: "SET_PANEL_PATH", anchor: located.anchor, value: resolved });
          dispatch({ type: "SET_PANEL_VISIBLE", anchor: located.anchor, value: true });
        }
      },
    };
  }, [dock, mobile, mobilePanelTabs, scope]);
  return { panelActivePaths };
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
export function useToolTabSelectionEffects({ extraWindowInstancesRef, spawnedWorkspacesRef, mountedWindowIdsRef, agentDeferredPlansRef, agentArtifactRouteRef, sessionRef, spawnedAppsRef, loadedPluginsRef, onActionRef, activeWindowIdRef, leftoverInspectionIdsRef, leftoverInspectionEpoch, dock, panels, dispatch, uiRefreshCacheRef, refreshUi, reportRefreshFault, activeWindowId, spawnedIdsRef, detailsOverrideTabId, detailsOverrideAnchor, studioOverrideAnchor, mobile, mobilePanelPath, mobilePanelTabs, session, panelActivePaths, activeToolId, onActionStable, toolGeneration }: Pick<ReturnType<typeof useDockModel>, "spawnedWorkspacesRef" | "mountedWindowIdsRef" | "agentDeferredPlansRef" | "agentArtifactRouteRef" | "sessionRef" | "spawnedAppsRef" | "loadedPluginsRef" | "onActionRef" | "activeWindowIdRef" | "leftoverInspectionIdsRef" | "leftoverInspectionEpoch" | "dock" | "panels" | "dispatch" | "uiRefreshCacheRef" | "refreshUi" | "reportRefreshFault" | "activeWindowId" | "spawnedIdsRef" | "mobile" | "mobilePanelPath" | "mobilePanelTabs" | "session" | "activeToolId" | "onActionStable" | "toolGeneration"> & Pick<ReturnType<typeof useOverrideAnchorsAndIntroductionIds>, "detailsOverrideTabId" | "detailsOverrideAnchor" | "studioOverrideAnchor"> & Pick<ReturnType<typeof usePanelPathsAndOverrideReveals>, "panelActivePaths"> & Pick<ShellCoreAfterCommandBar, "extraWindowInstancesRef">) {
  useEffect(() => {
    agentArtifactRouteRef.current = createAgentArtifactRouteV1({ agentDeferredPlansRef, sessionRef, spawnedAppsRef, loadedPluginsRef, onActionRef, activeWindowIdRef, ownsWindow: (instanceId, pluginId, windowId, windowKindId) => {
      if (!mountedWindowIdsRef.current.has(windowId)) return false;
      const primary = sessionRef.current;
      if (primary && String(primary.instanceId) === instanceId && primary.pluginId === pluginId) return sessionWindowInstances(primary.app, extraWindowInstancesRef.current).some(window => window.id === windowId && (windowKindId === undefined || window.windowKindId === windowKindId));
      const spawned = spawnedAppsRef.current.find(entry => String(entry.instanceId) === instanceId && entry.pluginId === pluginId);
      return !!spawned && (spawnedWorkspacesRef.current.read(spawned)?.windows ?? []).some(window => spawnedWindowInstanceIdV1(spawned.id, window.id) === windowId && (windowKindId === undefined || window.windowKindId === windowKindId));
    } });
  }, []);

  useEffect(() => {
    const leftoverIds = leftoverInspectionIdsRef.current.length > 0 ? leftoverInspectionIdsRef.current : leftoverWorldSelectionOverlayV1()?.ids ?? [];
    if (leftoverInspectionEpoch === 0 || leftoverIds.length === 0) return;
    const located = findPanelTabInDock(dock, FRAMEWORK_PANEL_TAB_INSPECTION_ID);
    if (located) {
      const resolved = findPanelTabPath(dock.anchors[located.anchor], FRAMEWORK_PANEL_TAB_INSPECTION_ID);
      const current = panels[located.anchor]?.path ?? [];
      if (resolved && current.join("/") !== resolved.join("/")) dispatch({ type: "SET_PANEL_PATH", anchor: located.anchor, value: resolved });
      if (!panels[located.anchor]?.visible) dispatch({ type: "SET_PANEL_VISIBLE", anchor: located.anchor, value: true });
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
    if (panelBodies.length === 0) return;
    void refreshUi(currentSession, { kind: "partial", panelBodies }).catch((error: unknown) => reportRefreshFault(currentSession.pluginId, error));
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
   * Skipped wholesale (leaving `toolTabSelectionRef` untouched) while the Tool category is not the active
   * root, so an armed tool survives browsing the Command palette and is reconciled again on re-entry.
   */
  const toolTabSelectionRef = useRef<ToolTabSelection | null>(null);
  const pendingToolActivateRef = useRef<string | null | undefined>(undefined);
  const revealedToolIdRef = useRef<string | null>(null);
  useEffect(() => {
    if (!session) return;
    const toolAnchor = findPanelTabInDock(dock, FRAMEWORK_CATEGORY_TOOL_ID)?.anchor ?? "bottom-middle";
    const toolCategoryTabs = mobile ? mobilePanelTabs : dock.anchors[toolAnchor];
    const branchPath = findPanelTabPath(toolCategoryTabs, FRAMEWORK_CATEGORY_TOOL_ID);
    if (!branchPath) return;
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
    const { next, effect } = reconcileToolTabSelection(toolTabSelectionRef.current, activeToolId, selectedToolId);
    toolTabSelectionRef.current = next;
    if (effect.kind === "activate") {
      pendingToolActivateRef.current = effect.toolId;
      void onActionStable({ controllerId: session.app.controllerId, action: SET_ACTIVE_TOOL_ACTION_ID, args: { toolId: effect.toolId ?? "", expectedGeneration: toolGeneration() } });
      return;
    }
    if (effect.kind === "select") {
      const value = (effect.toolId ? findPanelTabPath(toolCategoryTabs, `tool.${effect.toolId}`) : undefined) ?? branchPath;
      dispatch(mobile ? { type: "SET_MOBILE_PANEL_PATH", value } : { type: "SET_PANEL_PATH", anchor: toolAnchor, value });
    }
  }, [activeToolId, dock, mobile, mobilePanelPath, mobilePanelTabs, onActionStable, panelActivePaths, session, toolGeneration]);
}
