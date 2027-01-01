/** 🪝️ Binds the live React chrome to the agent bridge: fills the shell port the bridge observes and drives, and publishes the state whenever the chrome changes, whoever changed it. */
import { builtinUiThemes } from "@semio-tech/ui-react";
import { supersedeGateV1 } from "../../../🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts";
import { flushSync, useEffect } from "../../../⚛️react-port/🟦️.ts";
import { setAppearance, setKeybindingOverride, setLayout, setLocale, setOperationRevealDelay, setTerminology, setTheme } from "@semio-tech/framework/config/mutations";
import { dialectCoordinate, type AppRole } from "@semio-tech/framework";
import { encodeBackboneWorkerRequest } from "@semio-tech/framework/backbone";
import { agentDispatchAnswerV1, declareAgentDispatchV1 } from "../../🚧️agent-replacement-guard/🟦️.ts";
import type { AgentShellNoticeV1 } from "../../../🔗️AgentBridge/🟢️shared/🟦️.tsx";
import { buildActiveExampleAction } from "../../../🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
import { planAgentOpenDialogV1 } from "../../🗨️agent-dialog-open/🟦️.ts";
import { focusWindowBodyV1 } from "../../🎯️focus-window/🟦️.ts";
import type { ShellCoreAfterPanelHosting } from "../../📋️panel-hosting/🟦️.tsx";
import { acceptsEditorTargetV1 } from "./editor-targets.ts";
import { AGENT_SHELL_TARGET_FAULT, executeAgentShellCommandV1, focusAgentWindowV1, projectShellStateV1, setAgentPanelPathV1, type AgentChromeV1, type AgentShellHostV1 } from "../🟦️.ts";
import { sessionWindowInstances } from "../../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { spawnedIdOfWindowInstanceV1, spawnedWindowInstanceIdV1 } from "../../🪟️spawned-program/🟦️.ts";
import { windowHostEventActionV1 } from "../../📨️window-invocation/🟦️.ts";

export function useAgentShellPortV1(core: ShellCoreAfterPanelHosting): void {
  const view = () => ({
    store: core.shellStateRef.current,
    layout: core.effectiveModeLayoutRef.current,
    openingPreferences: Object.fromEntries(core.openingPreferences.defaults.map((entry) => [`${dialectCoordinate(entry.dialect)}/${entry.role}`, `${entry.app.pluginId} ${entry.app.appId}`])),
    storageScope: "localStorage" as const,
    operationRevealDelayMs: core.operationRevealDelayBounds === undefined ? undefined : core.operationRevealDelay,
    keybindings: [...core.controlKeybindings].map(([controlId, keys]) => ({ controlId, keys })),
    windows: windows(),
  });
  const windows = () => {
    const session = core.sessionRef.current;
    const own = session ? sessionWindowInstances(session.app, core.extraWindowInstancesRef.current).map((instance) => ({ app: session.app, windowId: instance.id, kind: instance.windowKindId, instanceId: String(session.instanceId), ownerPluginId: session.pluginId })) : [];
    const spawned = (core.spawnedAppsRef.current ?? []).flatMap((entry) => {
      const app = core.loadedPlugins.find(plugin => plugin.handle.pluginId === entry.pluginId)?.manifest.apps.find(candidate => candidate.id === entry.appId);
      return (core.spawnedWorkspacesRef.current.read(entry)?.windows ?? []).map(instance => ({
        app, windowId: spawnedWindowInstanceIdV1(entry.id, instance.id), kind: instance.windowKindId, instanceId: String(entry.instanceId), ownerPluginId: entry.pluginId,
      }));
    });
    return [...own, ...spawned].filter(window => core.mountedWindowIdsRef.current.has(window.windowId));
  };
  const hasWindow = (windowId: string): boolean => core.mountedWindowIdsRef.current.has(windowId);
  const chrome: AgentChromeV1 = {
    dispatch: core.dispatch,
    mountedWindowIds: () => core.mountedWindowIdsRef.current,
    spawnedIds: () => core.spawnedIdsRef.current,
    spawnedApps: () => core.spawnedAppsRef.current,
    spawnedWorkspaces: core.spawnedWorkspacesRef.current,
    dock: core.dock,
    mobile: core.mobile,
    mobilePanelTabs: core.mobilePanelTabs,
    focusBody: (windowId) => void focusWindowBodyV1(windowId, core.scope.rootRef.current),
  };
  let sendLate: AgentShellNoticeV1 | undefined;
  let humanApproved = false;
  let answer: Promise<string | null> | undefined;
  const host: AgentShellHostV1 = {
    view,
    dispatch: core.dispatch,
    hasWindow,
    windowKindIds: () => core.sessionRef.current?.app.windowKinds.map((kind) => kind.id) ?? [],
    focusWindow: (windowId) => focusAgentWindowV1(chrome, windowId),
    setPanelPath: (anchor, path) => setAgentPanelPathV1(chrome, anchor, path),
    writeUtility: (windowId, utilityId) => core.writeUtilityRegister(windowId, utilityId, null).kind !== "refused",
    writeTool: (toolId) => core.writeToolRegister(toolId, null).kind !== "refused",
    openDialog: (command) => {
      const primary = core.sessionRef.current;
      const windowId = core.activeWindowIdRef.current;
      const spawnedId = windowId === null ? null : spawnedIdOfWindowInstanceV1(windowId, core.spawnedIdsRef.current);
      const binding = core.spawnedAppsRef.current.find(entry => entry.id === spawnedId);
      const app = binding && core.loadedPlugins.find(entry => entry.handle.pluginId === binding.pluginId)?.manifest.apps.find(entry => entry.id === binding.appId);
      const session = spawnedId === null ? primary : binding && app ? { pluginId: binding.pluginId, instanceId: binding.instanceId, app } : null;
      const plan = planAgentOpenDialogV1(session, command);
      if (!plan.ok) return plan.fault;
      const source = core.captureDialogOrigin(session);
      if (source === null) return "dialog.no-session";
      const target = spawnedId === null ? undefined : { origin: source, spawnedId };
      const mount = windowId === null ? undefined : core.mountedWindowOwnersRef.current.get(windowId);
      const dialog = core.makeOwnedDialog(
        plan.dialogId, target === undefined ? source : core.captureDialogOrigin(primary), plan.seedArgs, target,
        windowId === null ? undefined : { id: windowId, mount: mount ?? null },
      );
      if (dialog === null) return "dialog.no-session";
      core.dispatch({ type: "OPEN_DIALOG", value: dialog });
      return null;
    },
    setExample: (exampleId) => {
      const windowId = core.activeWindowIdRef.current;
      if (!core.focusedApp || !windowId) return false;
      const action = buildActiveExampleAction(core.focusedApp.controllerId, exampleId);
      const run = declareAgentDispatchV1(action.args as object, humanApproved);
      const instanceId = core.sessionRef.current?.instanceId;
      const notice = sendLate;
      const outcome = supersedeGateV1(core.sessionRef).allow().then<Readonly<{ kind: string; reason?: string }>>((allowed) => (allowed ? core.onAction({ ...action, provenance: { origin: "agent", windowId, causedBy: null } }) : { kind: "refused", reason: "the person kept the open document" }));
      answer = agentDispatchAnswerV1(run, outcome).then((fault) => {
        if (fault === null && notice && instanceId !== undefined) run.reportedFinal(() => notice(String(instanceId), { kind: "state", state: { lateReplacement: { verb: "setActiveExample" } } }));
        return fault;
      });
      return true;
    },
    switchApp: (pluginId, appId) => {
      if (!core.loadedPlugins.some((entry) => entry.handle.pluginId === pluginId && entry.manifest.apps.some((app) => app.id === appId))) return false;
      void core.switchToPluginApp(pluginId, appId);
      return true;
    },
    uninstallPlugin: (pluginId) => {
      if (!core.loadedPlugins.some((entry) => entry.handle.pluginId === pluginId)) return false;
      void core.uninstallPlugin(pluginId);
      return true;
    },
    installPlugin: (pluginId) => {
      if (![...core.catalog.plugins, ...core.catalog.extensions].some((target) => target.pluginId === pluginId)) return false;
      void core.installPlugin(pluginId);
      return true;
    },
    setPluginEnabled: (pluginId, enabled) => {
      if (core.catalog.extensions.some((target) => target.pluginId === pluginId)) {
        void core.setExtensionEnabled(pluginId, enabled);
        return true;
      }
      if (!enabled || !core.catalog.plugins.some((target) => target.pluginId === pluginId)) return false;
      void core.installPlugin(pluginId);
      return true;
    },
    quarantinePlugin: (pluginId) => {
      if (!core.loadedPlugins.some((entry) => entry.handle.pluginId === pluginId)) return false;
      core.dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId, value: "quarantined" });
      if (pluginId !== core.primaryPluginId) void core.uninstallPlugin(pluginId);
      return true;
    },
    resolveConflict: (conflictId, accept) => {
      if (!core.sessionRef.current) return false;
      core.dispatchResolveConflict(conflictId, accept ? "accept" : "discard");
      return true;
    },
    closeInferencePort: (documentId) => {
      if (!(documentId in core.shellStateRef.current.inference.portByRuntimeKey)) return false;
      const owner = core.inferencePortOwnerRef.current;
      if (owner?.runtimeKey === documentId) core.backboneWorkerRef.current?.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "service-operation", owner: owner.owner, serviceId: owner.serviceId, action: "close", operationEpoch: core.inferencePortEpochRef.current, payload: {} }) });
      core.dispatch({ type: "CLEAR_INFERENCE_PORT_FOR_DOCUMENT", runtimeKey: documentId });
      return true;
    },
    setOpeningPreference: (role, dialectId) => {
      const separator = role.lastIndexOf("/");
      const coordinate = role.slice(0, separator);
      const appRole = role.slice(separator + 1) as AppRole;
      if (dialectId === null) {
        const entry = core.openingPreferences.defaults.find((candidate) => candidate.role === appRole && dialectCoordinate(candidate.dialect) === coordinate);
        if (!entry) return false;
        core.dispatchClearDefaultApp(entry.dialect, entry.role);
        return true;
      }
      const [pluginId, appId] = dialectId.split(" ");
      const app = core.loadedPlugins.find((entry) => entry.handle.pluginId === pluginId)?.manifest.apps.find((candidate) => candidate.id === appId && candidate.role === appRole && dialectCoordinate(candidate.dialect) === coordinate);
      if (!app) return false;
      core.dispatchSetDefaultApp(app.dialect, appRole, { pluginId: pluginId!, appId: appId! });
      return true;
    },
    commitPreference: (preference) => {
      if (preference.kind === "locale") {
        if (preference.value !== "en" && preference.value !== "de") return false;
        core.commitUiPreference(setLocale(preference.value));
        core.dispatch({ type: "SET_UI_LOCALE", value: preference.value });
      } else if (preference.kind === "theme") {
        if (![...builtinUiThemes(), ...Object.values(core.shellStateRef.current.uiPrefs.uiCustomThemes)].some((theme) => theme.id === preference.value)) return false;
        core.commitUiPreference(setTheme(preference.value));
        core.dispatch({ type: "SET_UI_THEME_ID", value: preference.value });
      } else if (preference.kind === "layout") {
        if (preference.value !== "desktop" && preference.value !== "tablet") return false;
        core.commitUiPreference(setLayout(preference.value));
        core.dispatch({ type: "SET_UI_LAYOUT", value: preference.value });
      } else if (preference.kind === "terminology") {
        if (core.locks.terminology) return false;
        core.commitUiPreference(setTerminology(preference.value));
        core.dispatch({ type: "SET_UI_TERMINOLOGY", value: preference.value });
      } else if (preference.kind === "revealDelay") {
        if (core.operationRevealDelayBounds === undefined) return false;
        core.commitUiPreference(setOperationRevealDelay(preference.value));
      } else if (preference.kind === "keybinding") {
        core.commitUiPreference(setKeybindingOverride(preference.controlId, preference.keys));
        const { [preference.controlId]: _, ...others } = core.shellStateRef.current.uiPrefs.uiKeybindingOverrides;
        core.dispatch({ type: "SET_UI_KEYBINDING_OVERRIDES", value: preference.keys === null ? others : { ...others, [preference.controlId]: preference.keys } });
      } else {
        if (preference.value !== "system" && preference.value !== "light" && preference.value !== "dark") return false;
        core.commitUiPreference(setAppearance(preference.value));
        core.dispatch({ type: "SET_UI_APPEARANCE", value: preference.value });
      }
      return true;
    },
    setExtraWindows: (windows) => {
      const previous = core.extraWindowInstancesRef.current;
      const retired = previous.filter((instance) => !windows.some((window) => window.id === instance.id)).map((instance) => instance.id);
      const session = core.sessionRef.current;
      const commit = () => {
        core.extraWindowInstancesRef.current = windows;
        if (retired.length > 0) core.dispatch({ type: "WINDOWS_RETIRED", windowIds: retired, programIds: [] });
        core.dispatch({ type: "SET_EXTRA_WINDOW_INSTANCES", value: windows });
        const current = core.sessionRef.current;
        if (current) void core.refreshUi(current, { kind: "full" }, windows).catch((error: unknown) => core.reportRefreshFault(current.pluginId, error));
      };
      const mounted = retired.filter(hasWindow);
      if (!session || mounted.length === 0) {
        commit();
        return;
      }
      answer = Promise.all(mounted.map((id) => core.onActionStable(windowHostEventActionV1(session.app.controllerId, id, "retiring")))).then(() => {
        const live = core.sessionRef.current;
        if (live?.pluginId !== session.pluginId || live.instanceId !== session.instanceId || live.app.id !== session.app.id || core.extraWindowInstancesRef.current !== previous)
          return AGENT_SHELL_TARGET_FAULT;
        flushSync(commit);
        return null;
      }, () => AGENT_SHELL_TARGET_FAULT);
    },
    setTutorial: (tutorialId) => {
      if (tutorialId === null) core.stopTutorialRef.current();
      else {
        if (!core.activeTutorials.some((tutorial) => tutorial.id === tutorialId)) return false;
        core.startTutorialRef.current(tutorialId);
      }
      return true;
    },
    notice: (message, kind) => core.showTransientNoticeRef.current(message, kind === "success" ? "info" : kind),
  };
  core.applyAgentShellCommandRef.current = {
    observe: () => projectShellStateV1(view()),
    execute: (command, notice, approved) => {
      const snapshot = view();
      if (!acceptsEditorTargetV1(command, core, snapshot.windows)) return AGENT_SHELL_TARGET_FAULT;
      sendLate = notice;
      humanApproved = approved === true;
      answer = undefined;
      let fault: string | null = null;
      flushSync(() => {
        fault = executeAgentShellCommandV1(command, host, snapshot);
      });
      return fault ?? answer ?? null;
    },
  };
  const { layout, actionPane, commandPanel, overlays, tutorial, uiPrefs, sync, inference, merge, pluginRuntime } = core.shellState;
  useEffect(() => {
    core.agentBridge.publishShellState();
  }, [layout, actionPane, commandPanel, overlays, tutorial, uiPrefs, sync, inference, merge, pluginRuntime, core.effectiveModeLayout, core.openingPreferences, core.operationRevealDelay, core.controlKeybindings]);
}
