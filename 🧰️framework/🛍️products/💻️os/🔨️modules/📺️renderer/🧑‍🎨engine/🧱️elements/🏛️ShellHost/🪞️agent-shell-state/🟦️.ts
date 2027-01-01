/** 🪞️ The React shell's side of the MCP `ui_state`/`ui_command` tools: the pure projection of the real chrome into the shell schema's `ShellState`, and the executor that moves that chrome for every `ShellCommand`. A command this shell cannot honour is refused with a fault string, never acknowledged. */
import type { Anchor, ByAnchor, DockSkeleton as ShellDockSkeleton, DockTab, LayoutNode, ShellCommand, ShellState } from "@semio-tech/framework/shell";
import { defaultShellState, keybindingOwner } from "@semio-tech/framework/shell";
import type { ArtifactSyncStatus } from "@semio-tech/framework/backbone";
import type { DockSkeleton, DockTabSkeleton, PersistedAnchor } from "@semio-tech/framework";
import type { WindowLayoutNode } from "@semio-tech/ui-layout";
import { actionStageAddress, type ShellState as ShellStore } from "../../🐚️Shell/🗃️state-shapes/🟦️.ts";
import type { ShellAction } from "../../🐚️Shell/🎛️shell-actions/🟦️.ts";
import { findPanelTabInDock, findPanelTabPath, type PanelDock, type PanelTabNode } from "@semio-tech/ui-react";
import { spawnedIdOfWindowInstanceV1, spawnedWindowKindOfInstanceV1 } from "../🪟️spawned-program/🟦️.ts";
import type { SpawnedWorkspaceStoreV1 } from "../🪟️spawned-program/🗂️workspace/🟦️.ts";
import { agentPanelPathMatchesV1 } from "../🏗️dock-assembly/🪟️panel-reveal-and-tool-tabs/🧭️agent-panel-path.ts";

export const AGENT_SHELL_ANCHORS: readonly PersistedAnchor[] = ["top-left", "top-middle", "top-right", "right-middle", "bottom-right", "bottom-middle", "bottom-left", "left-middle"];

/** 🚫️ The command states a fact only this host observes (plugin supervision, sync, services, conflicts, storage); an agent may not invent it. */
export const AGENT_SHELL_HOST_OWNED_FAULT = "shell.host-owned";
/** 🚫️ The command names something this shell does not have. */
export const AGENT_SHELL_TARGET_FAULT = "shell.unknown-target";
/** 🚫️ The command's value is one this shell cannot take. */
export const AGENT_SHELL_VALUE_FAULT = "shell.invalid-value";

export type AgentShellViewV1 = Readonly<{
  store: ShellStore;
  /** 🪟️ The arrangement on screen: the user's layout, else the app's default. */
  layout: WindowLayoutNode | null;
  openingPreferences: Readonly<Record<string, string>>;
  storageScope: "localStorage" | "memory";
  /** ⏳️ The reveal delay in force; absent in a host without the preference. */
  operationRevealDelayMs: number | undefined;
  /** 🎹️ Every shortcut in force, overrides applied. */
  keybindings: readonly { readonly controlId: string; readonly keys: string }[];
  /** 👁️ Every window on screen with the live app instance that owns it. */
  windows: readonly AgentShellWindowV1[];
}>;

export type AgentShellWindowV1 = Readonly<{ windowId: string; kind: string; instanceId: string; ownerPluginId: string }>;

/** 🎛️ What the executor moves. Every member is the same call the chrome's own controls make. */
export type AgentShellPreferenceV1 =
  | { readonly kind: "locale" | "theme" | "appearance" | "layout" | "terminology"; readonly value: string }
  | { readonly kind: "revealDelay"; readonly value: number | null }
  | { readonly kind: "keybinding"; readonly controlId: string; readonly keys: string | null };

export type AgentShellHostV1 = Readonly<{
  view: () => AgentShellViewV1;
  dispatch: (action: ShellAction) => void;
  hasWindow: (windowId: string) => boolean;
  focusWindow: (windowId: string | null) => boolean;
  windowKindIds: () => readonly string[];
  setPanelPath: (anchor: Anchor, path: readonly string[]) => boolean;
  writeUtility: (windowId: string, utilityId: string | null) => boolean;
  writeTool: (toolId: string | null) => boolean;
  openDialog: (command: Extract<ShellCommand, { type: "openDialog" }>) => string | null;
  setExample: (exampleId: string) => boolean;
  switchApp: (pluginId: string, appId: string) => boolean;
  uninstallPlugin: (pluginId: string) => boolean;
  installPlugin: (pluginId: string) => boolean;
  setPluginEnabled: (pluginId: string, enabled: boolean) => boolean;
  quarantinePlugin: (pluginId: string) => boolean;
  resolveConflict: (conflictId: string, accept: boolean) => boolean;
  closeInferencePort: (documentId: string) => boolean;
  setOpeningPreference: (role: string, dialectId: string | null) => boolean;
  commitPreference: (preference: AgentShellPreferenceV1) => boolean;
  setExtraWindows: (windows: readonly { readonly id: string; readonly windowKindId: string; readonly title: string }[]) => void;
  setTutorial: (tutorialId: string | null) => boolean;
  notice: (message: string, kind: "info" | "success" | "warning" | "error") => void;
}>;

const byAnchor = <T,>(value: (anchor: PersistedAnchor) => T): ByAnchor<T> => Object.fromEntries(AGENT_SHELL_ANCHORS.map((anchor) => [anchor, value(anchor)])) as ByAnchor<T>;

const windowIdOf = (node: { readonly instanceId?: string; readonly windowKindId: string }): string => node.instanceId ?? node.windowKindId;

export function shellLayoutNodeV1(node: WindowLayoutNode): LayoutNode {
  if (node.kind === "window") return { kind: "leaf", windowId: windowIdOf(node) };
  const children = node.children.map(shellLayoutNodeV1);
  if (node.kind === "stack") return { kind: "stack", activeWindowId: node.activeWindowId ?? null, children };
  const sizes = node.children.map((child) => ("size" in child ? child.size : undefined));
  return { kind: "split", orientation: node.axis, children, sizes: sizes.every((size) => size !== undefined) ? (sizes as number[]) : [] };
}

/** 🧱️ `null` when a leaf names no window this app can show, or a stack holds anything but leaves. */
export function windowLayoutNodeV1(node: LayoutNode, kindOf: (windowId: string) => string | null): WindowLayoutNode | null {
  const leaf = (windowId: string) => {
    const windowKindId = kindOf(windowId);
    return windowKindId === null ? null : { kind: "window" as const, windowKindId, ...(windowKindId === windowId ? {} : { instanceId: windowId }) };
  };
  if (node.kind === "leaf") return leaf(node.windowId);
  if (node.kind === "stack") {
    const children = node.children.map((child) => (child.kind === "leaf" ? leaf(child.windowId) : null));
    if (children.some((child) => child === null)) return null;
    return { kind: "stack", ...(node.activeWindowId === null ? {} : { activeWindowId: node.activeWindowId }), children: children.map((child) => child!) };
  }
  const children = node.children.map((child, index) => {
    const converted = windowLayoutNodeV1(child, kindOf);
    if (converted === null) return null;
    const panel = converted.kind === "window" ? { kind: "stack" as const, children: [converted] } : converted;
    return node.sizes.length === node.children.length ? { ...panel, size: node.sizes[index]! } : panel;
  });
  if (children.some((child) => child === null)) return null;
  return { kind: "split", axis: node.orientation, children: children.map((child) => child!) };
}

const shellDockTab = (tab: DockTabSkeleton): DockTab => ({ id: tab.id, children: (tab.children ?? []).map(shellDockTab), trees: [...(tab.trees ?? [])] });
const storeDockTab = (tab: DockTab): DockTabSkeleton => ({ id: tab.id, ...(tab.children.length > 0 ? { children: tab.children.map(storeDockTab) } : {}), ...(tab.trees.length > 0 ? { trees: [...tab.trees] } : {}) });
export const shellDockSkeletonV1 = (dock: DockSkeleton): ShellDockSkeleton => ({ anchors: byAnchor((anchor) => dock.anchors[anchor].map(shellDockTab)) });
export const storeDockSkeletonV1 = (dock: ShellDockSkeleton): DockSkeleton => ({ version: 3, anchors: byAnchor((anchor) => dock.anchors[anchor].map(storeDockTab)) });

/** 🚦️ The backbone's sync health in the shell schema's four states: a refused write first, then unacknowledged work. */
export function agentSyncStatusV1(status: ArtifactSyncStatus): ShellState["syncStatusByDocument"][string] {
  if (status.writeFailure) return { kind: "errored", message: status.writeFailure.message ?? status.writeFailure.code };
  if (status.remote.kind === "connecting" || (status.remote.kind === "live" && status.pendingMutations > 0)) return { kind: "syncing" };
  return status.persisted && status.pendingMutations === 0 ? { kind: "clean" } : { kind: "dirty" };
}

const APP_LABEL_GROUP_SUFFIX = "Labels";

/** 📸️ The store's own facts in the shell schema; `revision` is the publisher's to stamp. */
export function projectShellStateV1(view: AgentShellViewV1): ShellState {
  const { store } = view;
  const { pluginRuntime, layout, actionPane, commandPanel, overlays, tutorial, uiPrefs, sync, inference, merge, windowUi } = store;
  const session = pluginRuntime.session;
  const appLabels = Object.fromEntries(
    Object.entries(windowUi.appLabelsOverlay).flatMap(([group, labels]) => Object.entries(labels as Readonly<Record<string, string>>).map(([id, text]) => [`${group.endsWith(APP_LABEL_GROUP_SUFFIX) ? group.slice(0, -APP_LABEL_GROUP_SUFFIX.length) : group}.${id}`, text])),
  );
  const stagedActionArgs: ShellState["stagedActionArgs"] = Object.create(null);
  for (const [key, args] of Object.entries(actionPane.stagedArgsByKey)) {
    const [windowId, actionId] = actionStageAddress(key);
    (stagedActionArgs[windowId] ??= Object.create(null))[actionId] = { ...args };
  }
  return {
    ...defaultShellState(),
    loadedPlugins: pluginRuntime.loadedPlugins.map((plugin) => ({ pluginId: plugin.handle.pluginId, moduleUrl: "", label: plugin.manifest.label === undefined ? null : String(typeof plugin.manifest.label === "string" ? plugin.manifest.label : JSON.stringify(plugin.manifest.label)) })),
    pluginStatusById: Object.fromEntries(Object.entries(pluginRuntime.pluginStatusById).map(([id, status]) => [id, status === "failed" ? { kind: "errored", message: status } : status === "loaded" || status === "available" ? { kind: "open" } : { kind: "collapsed" }])),
    pluginSupervisorById: Object.fromEntries(Object.entries(pluginRuntime.pluginSupervisorById).map(([id, state]) => [id, { healthy: state !== "crashed" && state !== "quarantined", restartCount: 0, lastSignalMs: null }])),
    activeSession: session === null ? null : { pluginId: session.pluginId, appId: session.app.id, instanceId: session.instanceId },
    sessionError: pluginRuntime.error,
    appLabelsOverlay: session === null || Object.keys(appLabels).length === 0 ? {} : { [session.app.id]: appLabels },
    actionPaneFoldedByWindow: { ...actionPane.foldedByWindowId },
    actionPaneExpandedByWindow: { ...actionPane.expandedByWindowId },
    stagedActionArgs,
    activeUtilityByWindow: { ...actionPane.activeUtilityByWindowId },
    activeToolId: actionPane.activeToolId,
    commandPanelExpanded: commandPanel.expandedCommandId,
    stagedCommandArgs: Object.fromEntries(Object.entries(commandPanel.stagedArgsByCommandId).map(([id, args]) => [id, { ...args }])),
    panelsVisible: byAnchor((anchor) => layout.panels[anchor].visible),
    panelsSize: byAnchor((anchor) => layout.panels[anchor].size),
    panelsPath: byAnchor((anchor) => [...layout.panels[anchor].path]),
    dockOverride: layout.dockOverride === null ? null : shellDockSkeletonV1(layout.dockOverride),
    panelPathMemory: { ...layout.panelPathMemory },
    treeOpenStates: { ...layout.treeOpenStates },
    activeWindowId: layout.activeWindowId,
    shellLayout: view.layout === null ? null : shellLayoutNodeV1(view.layout),
    activeExampleId: layout.activeExampleId,
    mobilePanelPath: [...layout.mobilePanelPath],
    mobilePanelVisible: layout.mobilePanelVisible,
    extraWindows: layout.extraWindowInstances.map((instance) => ({ windowId: instance.id, kind: instance.windowKindId, params: { title: instance.title } })),
    observedWindows: view.windows.map(({ windowId, kind }) => ({ windowId, kind })),
    selectionRoutesByWindow: Object.fromEntries(view.windows.map(({ windowId, instanceId, ownerPluginId }) => [windowId, { instanceId, ownerPluginId }])),
    windowTitlesById: { ...layout.windowTitlesById },
    windowIconsById: { ...layout.windowIconsById },
    searchOpen: overlays.searchOpen,
    findOpen: overlays.findOpen,
    introductionStepIndex: overlays.introductionStepIndex,
    introductionAutoStartedKeys: [...overlays.introductionAutoStartedKeys],
    introductionCompletedInteractions: [...overlays.introductionCompletedInteractions],
    dialogStack: overlays.dialogs.map(dialog => ({ dialogId: dialog.dialogId, seedArgs: dialog.seedArgs ?? null })),
    transientNotice: overlays.transientNotice === null ? null : { message: overlays.transientNotice.message, kind: overlays.transientNotice.kind === "fatal" ? "error" : overlays.transientNotice.kind, expiresAtMs: null },
    openWithFocusRole: overlays.openWithFocusRole,
    activeTutorialId: tutorial.activeTutorialId,
    uiLocale: uiPrefs.uiLocale,
    uiThemeId: uiPrefs.uiThemeId,
    uiAppearance: uiPrefs.uiAppearance,
    uiLayout: uiPrefs.uiLayout,
    ...(uiPrefs.uiTerminology ? { uiTerminology: uiPrefs.uiTerminology } : {}),
    ...(view.operationRevealDelayMs === undefined ? {} : { operationRevealDelayMs: view.operationRevealDelayMs }),
    ...(Object.keys(uiPrefs.uiKeybindingOverrides).length > 0 ? { keybindingOverrides: { ...uiPrefs.uiKeybindingOverrides } } : {}),
    ...(view.keybindings.length > 0 ? { observedKeybindings: view.keybindings.map(({ controlId, keys }) => ({ controlId, keys })) } : {}),
    uiDriverDraft: uiPrefs.uiDriverDraft === null ? null : { driverId: uiPrefs.uiDriverDraft.id, label: uiPrefs.uiDriverDraft.id, config: uiPrefs.uiDriverDraft },
    uiThemeDraft: uiPrefs.uiThemeDraft === null ? null : { themeId: uiPrefs.uiThemeDraft.id, label: uiPrefs.uiThemeDraft.id, config: uiPrefs.uiThemeDraft },
    syncBackboneUri: sync.syncBackboneUri,
    syncCardKind: sync.syncCardKind,
    syncDraftPath: sync.syncDraftPath,
    syncStatusByDocument: Object.fromEntries(Object.entries(sync.syncStatusByDocumentId).map(([id, status]) => [id, agentSyncStatusV1(status)])),
    inferencePortByDocument: Object.fromEntries(Object.entries(inference.portByRuntimeKey).map(([id, port]) => [id, { owner: port.owner, serviceId: port.serviceId, payload: port }])),
    mergePolicy: merge.mergePolicy,
    conflicts: merge.conflicts.map((conflict) => ({ conflictId: conflict.id, documentId: "", description: conflict.messages.map((message) => message.code).join(", ") })),
    selectedConflictId: merge.selectedConflictId,
    storageScope: view.storageScope,
    openingPreferences: { ...view.openingPreferences },
  };
}

const idFault = (ok: boolean): string | null => (ok ? null : AGENT_SHELL_TARGET_FAULT);

/** ⚙️ Moves the real chrome for one command; `null` on success, else the fault the gateway reports. */
export function executeAgentShellCommandV1(command: ShellCommand, host: AgentShellHostV1, view = host.view()): string | null {
  const { dispatch } = host;
  const empty = (value: string): boolean => value.trim().length === 0;
  const ownsWindow = (windowId: string): boolean => !empty(windowId) && host.hasWindow(windowId);
  const windowKindOf = (windowId: string): string | null => {
    const extra = view.store.layout.extraWindowInstances.find((instance) => instance.id === windowId);
    return extra?.windowKindId ?? (host.windowKindIds().includes(windowId) ? windowId : null);
  };
  switch (command.type) {
    case "setDocumentSyncStatus":
    case "setDocumentInferencePort":
    case "setConflicts":
    case "setStorageScope":
      return AGENT_SHELL_HOST_OWNED_FAULT;
    case "registerLoadedPlugin":
      return command.plugin.moduleUrl !== "" || command.plugin.label !== null ? AGENT_SHELL_HOST_OWNED_FAULT : idFault(host.installPlugin(command.plugin.pluginId));
    case "setPluginStatus":
      return command.status.kind === "errored" ? AGENT_SHELL_HOST_OWNED_FAULT : idFault(host.setPluginEnabled(command.pluginId, command.status.kind === "open"));
    case "setPluginSupervisorState":
      if (command.state.restartCount !== 0 || command.state.lastSignalMs !== null) return AGENT_SHELL_HOST_OWNED_FAULT;
      return idFault(command.state.healthy ? host.installPlugin(command.pluginId) : host.quarantinePlugin(command.pluginId));
    case "clearDocumentInferencePort":
      return idFault(host.closeInferencePort(command.documentId));
    case "setOpeningPreference":
      return idFault(host.setOpeningPreference(command.role, command.dialectId));
    case "resolveConflict":
      return idFault(view.store.merge.conflicts.some((conflict) => conflict.id === command.conflictId) && host.resolveConflict(command.conflictId, command.accept));
    case "unregisterLoadedPlugin":
      return idFault(host.uninstallPlugin(command.pluginId));
    case "setActiveSession":
      return command.session === null ? AGENT_SHELL_HOST_OWNED_FAULT : idFault(host.switchApp(command.session.pluginId, command.session.appId));
    case "setSessionError":
      dispatch({ type: "SET_ERROR", value: command.error });
      return null;
    case "setAppLabelOverride": {
      const separator = command.labelKey.indexOf(".");
      const group = `${command.labelKey.slice(0, separator)}${APP_LABEL_GROUP_SUFFIX}` as keyof ShellStore["windowUi"]["appLabelsOverlay"];
      const id = command.labelKey.slice(separator + 1);
      if (separator < 1 || view.store.pluginRuntime.session?.app.id !== command.appId || !(group in view.store.windowUi.appLabelsOverlay)) return AGENT_SHELL_TARGET_FAULT;
      dispatch({
        type: "SET_APP_LABELS_OVERLAY",
        value: (current) => {
          const labels = { ...(current[group] as Readonly<Record<string, string>>) };
          if (command.value === null) delete labels[id];
          else labels[id] = command.value;
          return { ...current, [group]: labels };
        },
      });
      return null;
    }
    case "setActionPaneFolded":
      if (!ownsWindow(command.windowId)) return AGENT_SHELL_TARGET_FAULT;
      dispatch({ type: "SET_ACTION_PANE_FOLDED", windowId: command.windowId, value: command.folded });
      return null;
    case "setActionPaneExpanded":
      if (!ownsWindow(command.windowId)) return AGENT_SHELL_TARGET_FAULT;
      dispatch({ type: "SET_ACTION_PANE_EXPANDED", windowId: command.windowId, value: command.actionId });
      return null;
    case "stageActionArg":
      if (!ownsWindow(command.windowId) || empty(command.actionId) || empty(command.argId)) return AGENT_SHELL_TARGET_FAULT;
      dispatch({ type: "STAGE_ACTION_ARG", windowId: command.windowId, actionId: command.actionId, argId: command.argId, value: command.value });
      return null;
    case "resetActionArgs":
      if (!ownsWindow(command.windowId) || empty(command.actionId)) return AGENT_SHELL_TARGET_FAULT;
      dispatch({ type: "RESET_ACTION_ARGS", windowId: command.windowId, actionId: command.actionId });
      return null;
    case "setActiveUtility":
      return idFault(ownsWindow(command.windowId) && host.writeUtility(command.windowId, command.utilityId));
    case "setActiveTool":
      return idFault(host.writeTool(command.toolId));
    case "setCommandExpanded":
      dispatch({ type: "SET_COMMAND_EXPANDED", value: command.commandId });
      return null;
    case "stageCommandArg":
      if (empty(command.commandId) || empty(command.argId)) return AGENT_SHELL_TARGET_FAULT;
      dispatch({ type: "STAGE_COMMAND_ARG", commandId: command.commandId, argId: command.argId, value: command.value });
      return null;
    case "resetCommandArgs":
      if (empty(command.commandId)) return AGENT_SHELL_TARGET_FAULT;
      dispatch({ type: "RESET_COMMAND_ARGS", commandId: command.commandId });
      return null;
    case "setPanelVisible":
      dispatch({ type: "SET_PANEL_VISIBLE", anchor: command.anchor, value: command.visible });
      return null;
    case "setPanelSize":
      if (!Number.isFinite(command.size) || command.size < 0) return AGENT_SHELL_VALUE_FAULT;
      dispatch({ type: "SET_PANEL_SIZE", anchor: command.anchor, value: command.size });
      return null;
    case "setPanelPath":
      return idFault(host.setPanelPath(command.anchor, command.path));
    case "setDockOverride":
      dispatch({ type: "SET_DOCK_OVERRIDE", value: command.dock === null ? null : storeDockSkeletonV1(command.dock) });
      return null;
    case "setPanelPathMemory":
      dispatch({
        type: "SET_PANEL_PATH_MEMORY",
        value: (current) => {
          const next = { ...current };
          if (command.path === null) delete next[command.panelKey];
          else next[command.panelKey] = command.path;
          return next;
        },
      });
      return null;
    case "setTreeOpenState":
      dispatch({ type: "SET_TREE_OPEN_STATE", id: command.treeId, open: command.open });
      return null;
    case "hydrateDockUi": {
      const restored = command.dock;
      dispatch({ type: "SET_DOCK_OVERRIDE", value: restored?.dock ? storeDockSkeletonV1(restored.dock) : null });
      if (restored) for (const anchor of AGENT_SHELL_ANCHORS) dispatch({ type: "SET_PANEL_VISIBLE", anchor, value: restored.panelsVisible[anchor] });
      return null;
    }
    case "resetDock":
      dispatch({ type: "RESET_DOCK" });
      return null;
    case "focusWindow":
      return idFault(host.focusWindow(command.windowId));
    case "setShellLayout": {
      if (command.layout === null) {
        dispatch({ type: "SET_SHELL_LAYOUT", value: null });
        return null;
      }
      const converted = windowLayoutNodeV1(command.layout, windowKindOf);
      if (converted === null) return AGENT_SHELL_TARGET_FAULT;
      dispatch({ type: "SET_SHELL_LAYOUT", value: converted });
      return null;
    }
    case "setActiveExample":
      return idFault(host.setExample(command.exampleId));
    case "setMobilePanelPath":
      dispatch({ type: "SET_MOBILE_PANEL_PATH", value: command.path });
      return null;
    case "setMobilePanelVisible":
      dispatch({ type: "SET_MOBILE_PANEL_VISIBLE", value: command.visible });
      return null;
    case "setExtraWindows": {
      const kinds = host.windowKindIds();
      if (command.windows.some((window) => empty(window.windowId) || !kinds.includes(window.kind))) return AGENT_SHELL_TARGET_FAULT;
      if (command.windows.some((window) => window.params !== null && window.params !== undefined && (typeof window.params !== "object" || Object.keys(window.params as object).some((key) => key !== "title")))) return AGENT_SHELL_VALUE_FAULT;
      host.setExtraWindows(command.windows.map((window) => ({ id: window.windowId, windowKindId: window.kind, title: (window.params as { readonly title?: string } | null)?.title ?? window.windowId })));
      return null;
    }
    case "setWindowTitle":
      if (empty(command.windowId)) return AGENT_SHELL_VALUE_FAULT;
      if (!ownsWindow(command.windowId)) return AGENT_SHELL_TARGET_FAULT;
      dispatch({ type: "SET_WINDOW_TITLE", windowId: command.windowId, title: command.title });
      return null;
    case "setWindowIcon":
      if (empty(command.windowId)) return AGENT_SHELL_VALUE_FAULT;
      if (!ownsWindow(command.windowId)) return AGENT_SHELL_TARGET_FAULT;
      dispatch({ type: "SET_WINDOW_ICON", windowId: command.windowId, iconId: command.icon as Extract<ShellAction, { type: "SET_WINDOW_ICON" }>["iconId"] });
      return null;
    case "setSearchOpen":
      dispatch({ type: "SET_SEARCH_OPEN", value: command.open });
      return null;
    case "setFindOpen":
      dispatch({ type: "SET_FIND_OPEN", value: command.open });
      return null;
    case "autoStartIntroduction":
      dispatch({ type: "AUTO_START_INTRODUCTION", key: command.key });
      return null;
    case "setIntroductionStep":
      dispatch({ type: "SET_INTRODUCTION_STEP", value: command.stepIndex });
      return null;
    case "completeIntroductionInteraction":
      dispatch({ type: "COMPLETE_INTRODUCTION_INTERACTION", index: command.interactionIndex });
      return null;
    case "openDialog":
      return host.openDialog(command);
    case "closeDialog": {
      const dialogs = view.store.overlays.dialogs;
      if (command.dialogId === null) {
        const top = dialogs.at(-1);
        if (top !== undefined) dispatch({ type: "CLOSE_DIALOG", openingId: top.openingId });
        return null;
      }
      const dialog = dialogs.findLast(entry => entry.dialogId === command.dialogId);
      if (dialog === undefined) return AGENT_SHELL_TARGET_FAULT;
      dispatch({ type: "RETIRE_DIALOGS", openingIds: [dialog.openingId] });
      return null;
    }
    case "showTransientNotice":
      host.notice(command.notice.message, command.notice.kind);
      return null;
    case "dismissTransientNotice":
      dispatch({ type: "SET_TRANSIENT_NOTICE", value: null });
      return null;
    case "setOpenWithFocusRole":
      dispatch({ type: "SET_OPEN_WITH_FOCUS_ROLE", value: command.role as Extract<ShellAction, { type: "SET_OPEN_WITH_FOCUS_ROLE" }>["value"] });
      return null;
    case "setActiveTutorial":
      return idFault(host.setTutorial(command.tutorialId));
    case "setUiLocale":
      return idFault(host.commitPreference({ kind: "locale", value: command.locale }));
    case "setUiThemeId":
      return empty(command.themeId) ? AGENT_SHELL_VALUE_FAULT : idFault(host.commitPreference({ kind: "theme", value: command.themeId }));
    case "setUiAppearance":
      return idFault(host.commitPreference({ kind: "appearance", value: command.appearance }));
    case "setUiLayout":
      return idFault(host.commitPreference({ kind: "layout", value: command.layout }));
    case "setUiTerminology":
      return empty(command.terminology) ? AGENT_SHELL_VALUE_FAULT : idFault(host.commitPreference({ kind: "terminology", value: command.terminology }));
    case "setOperationRevealDelay":
      return idFault(host.commitPreference({ kind: "revealDelay", value: command.delayMs }));
    case "setKeybinding": {
      if (empty(command.controlId) || empty(command.keys)) return AGENT_SHELL_VALUE_FAULT;
      const owner = keybindingOwner(host.view().keybindings, command.controlId, command.keys);
      if (owner !== null) return `shell.keybinding-conflict: ${command.keys} → ${owner}`;
      return idFault(host.commitPreference({ kind: "keybinding", controlId: command.controlId, keys: command.keys }));
    }
    case "resetKeybinding":
      return empty(command.controlId) ? AGENT_SHELL_VALUE_FAULT : idFault(host.commitPreference({ kind: "keybinding", controlId: command.controlId, keys: null }));
    case "setUiDriverDraft":
      dispatch({ type: "SET_UI_DRIVER_DRAFT", value: command.draft === null ? null : (command.draft.config as ShellStore["uiPrefs"]["uiDriverDraft"]) });
      return null;
    case "setUiThemeDraft":
      dispatch({ type: "SET_UI_THEME_DRAFT", value: command.draft === null ? null : (command.draft.config as ShellStore["uiPrefs"]["uiThemeDraft"]) });
      return null;
    case "setSyncBackboneUri":
      dispatch({ type: "SET_SYNC_BACKBONE_URI", value: command.uri });
      return null;
    case "setSyncCardKind":
      dispatch({ type: "SET_SYNC_CARD_KIND", value: command.kind });
      return null;
    case "setSyncDraftPath":
      dispatch({ type: "SET_SYNC_DRAFT_PATH", value: command.path });
      return null;
    case "setMergePolicy":
      dispatch({ type: "SET_MERGE_POLICY", value: command.policy });
      return null;
    case "selectConflict":
      if (command.conflictId !== null && !view.store.merge.conflicts.some((conflict) => conflict.id === command.conflictId)) return AGENT_SHELL_TARGET_FAULT;
      dispatch({ type: "SET_SELECTED_CONFLICT_ID", value: command.conflictId });
      return null;
    default: {
      const exhaustive: never = command;
      return `shell.unknown-command:${JSON.stringify(exhaustive)}`;
    }
  }
}

/** 🪟️ The live facts the two chrome moves below need: which windows are mounted, the spawned programs that own some of them, and the dock tabs. */
export type AgentChromeV1 = Readonly<{
  dispatch: (action: ShellAction) => void;
  mountedWindowIds: () => ReadonlySet<string>;
  spawnedIds: () => readonly string[];
  spawnedApps: () => readonly Readonly<{ id: string }>[];
  spawnedWorkspaces: SpawnedWorkspaceStoreV1;
  dock: PanelDock;
  mobile: boolean;
  mobilePanelTabs: readonly PanelTabNode[];
  focusBody: (windowId: string) => void;
}>;

export function focusAgentWindowV1(chrome: AgentChromeV1, windowId: string | null): boolean {
  if (windowId !== null) {
    if (!chrome.mountedWindowIds().has(windowId)) return false;
    const owner = spawnedIdOfWindowInstanceV1(windowId, chrome.spawnedIds());
    if (owner !== null) {
      const entry = chrome.spawnedApps().find((item) => item.id === owner) as Parameters<SpawnedWorkspaceStoreV1["read"]>[0] | undefined;
      const workspace = entry ? chrome.spawnedWorkspaces.read(entry) : undefined;
      const guest = spawnedWindowKindOfInstanceV1(windowId, chrome.spawnedIds());
      if (!entry || !workspace || !guest || !workspace.windows.some((item) => item.id === guest)) return false;
      chrome.spawnedWorkspaces.replace(entry, workspace.generation, workspace.layout, guest, workspace.nextWindowOrdinal);
    }
  }
  chrome.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: windowId });
  if (windowId !== null) chrome.focusBody(windowId);
  return true;
}

/** 🗂️ Selects a dock tab path at its anchor; an empty path folds the anchor's selection. */
export function setAgentPanelPathV1(chrome: AgentChromeV1, anchor: Anchor, path: readonly string[]): boolean {
  const tabId = path.at(-1);
  if (tabId === undefined) {
    chrome.dispatch({ type: "SET_PANEL_PATH", anchor, value: [] });
    return true;
  }
  const located = findPanelTabInDock(chrome.dock, tabId);
  const resolved = located ? findPanelTabPath(chrome.dock.anchors[located.anchor], tabId) : undefined;
  if (!located || !resolved || !agentPanelPathMatchesV1(anchor, located.anchor, path, resolved)) return false;
  if (!chrome.mobile) {
    chrome.dispatch({ type: "SET_PANEL_PATH", anchor: located.anchor, value: resolved });
    return true;
  }
  const mobilePath = findPanelTabPath(chrome.mobilePanelTabs, tabId);
  if (!mobilePath) return false;
  chrome.dispatch({ type: "SET_MOBILE_PANEL_PATH", value: mobilePath });
  chrome.dispatch({ type: "SET_MOBILE_PANEL_VISIBLE", value: true });
  return true;
}
