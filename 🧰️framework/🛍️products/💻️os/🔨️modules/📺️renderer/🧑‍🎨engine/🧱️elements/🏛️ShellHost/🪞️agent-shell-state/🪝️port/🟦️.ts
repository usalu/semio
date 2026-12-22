/** 🪝️ Binds the live React chrome to the agent bridge: fills the shell port the bridge observes and drives, and publishes the state whenever the chrome changes, whoever changed it. */
import { flushSync, useEffect } from "../../../⚛️react-port/🟦️.ts";
import { setAppearance, setLocale, setTheme } from "@semio-tech/framework/config/mutations";
import { dialectCoordinate, type AppRole } from "@semio-tech/framework";
import { encodeBackboneWorkerRequest } from "@semio-tech/framework/backbone";
import { buildActiveExampleAction } from "../../../🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
import { planAgentOpenDialogV1 } from "../../🗨️agent-dialog-open/🟦️.ts";
import { focusWindowBodyV1 } from "../../🎯️focus-window/🟦️.ts";
import type { ShellCoreAfterPanelHosting } from "../../📋️panel-hosting/🟦️.tsx";
import { executeAgentShellCommandV1, focusAgentWindowV1, projectShellStateV1, setAgentPanelPathV1, type AgentChromeV1, type AgentShellHostV1 } from "../🟦️.ts";

export function useAgentShellPortV1(core: ShellCoreAfterPanelHosting): void {
  const view: AgentShellHostV1["view"] = () => ({
    store: core.shellStateRef.current,
    layout: core.effectiveModeLayoutRef.current,
    openingPreferences: Object.fromEntries(core.openingPreferences.defaults.map((entry) => [`${dialectCoordinate(entry.dialect)}/${entry.role}`, `${entry.app.pluginId} ${entry.app.appId}`])),
    storageScope: "localStorage",
  });
  const hasWindow = (windowId: string): boolean => core.mountedWindowIdsRef.current.has(windowId) || core.extraWindowInstancesRef.current.some((instance) => instance.id === windowId);
  const chrome: AgentChromeV1 = {
    dispatch: core.dispatch,
    mountedWindowIds: () => core.mountedWindowIdsRef.current,
    spawnedIds: () => core.spawnedIdsRef.current,
    spawnedApps: () => core.spawnedAppsRef.current,
    spawnedWorkspaces: core.spawnedWorkspacesRef.current,
    dock: core.dock,
    mobile: core.mobile,
    mobilePanelTabs: core.mobilePanelTabs,
    focusBody: (windowId) => void focusWindowBodyV1(windowId),
  };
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
      const session = core.sessionRef.current;
      const plan = planAgentOpenDialogV1(session, command);
      if (!plan.ok) return plan.fault;
      const dialog = core.makeOwnedDialog(plan.dialogId, core.captureDialogOrigin(session), plan.seedArgs);
      if (dialog === null) return "dialog.no-session";
      core.liveDialogRef.current = dialog;
      core.dispatch({ type: "SET_DIALOG", value: dialog });
      return null;
    },
    setExample: (exampleId) => {
      if (!core.focusedApp) return false;
      void core.onAction(buildActiveExampleAction(core.focusedApp.controllerId, exampleId));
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
        core.commitUiPreference(setTheme(preference.value));
        core.dispatch({ type: "SET_UI_THEME_ID", value: preference.value });
      } else {
        if (preference.value !== "system" && preference.value !== "light" && preference.value !== "dark") return false;
        core.commitUiPreference(setAppearance(preference.value));
        core.dispatch({ type: "SET_UI_APPEARANCE", value: preference.value });
      }
      return true;
    },
    setExtraWindows: (windows) => {
      const retired = core.extraWindowInstancesRef.current.filter((instance) => !windows.some((window) => window.id === instance.id)).map((instance) => instance.id);
      core.extraWindowInstancesRef.current = windows;
      if (retired.length > 0) core.dispatch({ type: "WINDOWS_RETIRED", windowIds: retired, programIds: [] });
      core.dispatch({ type: "SET_EXTRA_WINDOW_INSTANCES", value: windows });
      const session = core.sessionRef.current;
      if (session) void core.refreshUi(session, { kind: "full" }, windows).catch((error: unknown) => core.reportRefreshFault(session.pluginId, error));
    },
    setTutorial: (tutorialId) => {
      if (tutorialId === null) core.stopTutorialRef.current();
      else {
        if (!core.activeTutorials.some((tutorial) => tutorial.id === tutorialId)) return false;
        core.startTutorialRef.current(tutorialId);
      }
      return true;
    },
    notice: (message, kind) => core.showTransientNoticeRef.current(message, kind),
  };
  core.applyAgentShellCommandRef.current = {
    observe: () => projectShellStateV1(view()),
    execute: (command) => {
      let fault: string | null = null;
      flushSync(() => {
        fault = executeAgentShellCommandV1(command, host);
      });
      return fault;
    },
  };
  const { layout, actionPane, commandPanel, overlays, tutorial, uiPrefs, sync, inference, merge, pluginRuntime } = core.shellState;
  useEffect(() => {
    core.agentBridge.publishShellState();
  }, [layout, actionPane, commandPanel, overlays, tutorial, uiPrefs, sync, inference, merge, pluginRuntime, core.effectiveModeLayout, core.openingPreferences]);
}
