/** 🛍️ Settings, app extensions and task manager tabs for the active shell. */
import { useEffect, useMemo, useRef } from "../../../⚛️react-port/🟦️.ts";
import { type VideoRenderJobRow } from "@semio-tech/framework";
import { setAppearance, setLayout, setLocale, setOperationRevealDelay, setTerminology } from "@semio-tech/framework/config/mutations";
import { type ElementsSurfaceAppearance, UI_TERMINOLOGY_NATIVE, type UiChromeLayout, type UiLocale } from "@semio-tech/ui-react";
import { appBreadcrumb, resolveAppBreadcrumb } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { resolveManifestLabel } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { actionBindingToActionDescriptor } from "../../../🗣️Interpreter/🎬️intent-descriptor/🟦️.ts";
import { toolRunPanelTasksV1, type ToolRunPanelControlV1 } from "../../../🛠️ShellHelpers/⏯️tool-run-panel/🟦️.ts";
import { createFrameworkChatPanelTab, createFrameworkTaskManagerPanelTab, createFrameworkSettingsPanelTab } from "../../../📌️ChromePanels/🟦️.tsx";
import { createFrameworkDisplayPanelTabs } from "../../../📌️ChromePanels/🖥️display-panel/🟦️.tsx";
import { type SettingsHostApi } from "../../../📌️ChromePanels/⚙️settings-general/🟦️.tsx";
import { createAppExtensionsPanelTab, type MarketplaceExtensionEntry } from "../../../📌️ChromePanels/🏪️marketplace-panel/🟦️.tsx";
import { AgentChatPanel } from "../../../💬️AgentChatPanel/🟦️.tsx";
import { TaskManagerWindow, installTasksV1, operationTasksV1, spawnedJobTasksV1, taskManagerToolRunIdV1, toolCallTasksV1, toolRunTasksV1, videoRenderExportTasksV1, iconRenderExportTasksV1, type TaskManagerDocumentTransferV1, type TaskManagerSourcesV1, type TaskManagerTaskV1 } from "../../../🧵️TaskManager/🟦️.tsx";
import { cancelOperationTaskV1, operationTasksSnapshotV1, subscribeOperationTasksV1 } from "../../🏁️operation-settle/🧵️tasks/🟦️.ts";
import type { DocumentExportBandSource } from "../../🏁️operation-settle/📥️handoff/🟦️.tsx";
import { cancelIconExport, iconExportJobsSnapshot, subscribeIconExportJobs, type IconExportRow } from "../../../🖼️IconRenderHost/📤️export/🟦️.ts";
import { cancelVideoRenderExportV1, subscribeVideoRenderExportJobsV1, videoRenderExportJobsSnapshotV1 } from "../../../🎥️VideoRenderHost/🟦️.ts";
import { cancelSpawnedJobV1, pluginRuntimeActivationRegistryV1, spawnedJobsSnapshotV1, subscribeSpawnedJobsV1, type SpawnedJobRowV1 } from "../../../🔌️PluginRuntime/🟦️.tsx";
import type { useThemeAndDriverState, useThemeSaveAndSettingsHostRef } from "../🎨️theme-and-driver-state/🟦️.tsx";
import { productOffersV1, useShellProduct } from "../../🛍️product/🟦️.ts";

/** ⚙ Builds the settings host and display tabs. */
export function useSettingsHost({ shortcuts, operationRevealDelay, operationRevealDelayBounds, session, uiTerminology, uiDriverId, uiDriverBase, uiDriverDirty, uiDriverList, setDriverId, setDriverField, saveDriver, deleteDriver, driverSaveLabel, setDriverSaveLabel, uiAppearance, commitUiPreference, noteOsCommand, uiLayout, mobile, dispatch, dockLayoutStore, dockUiStateStore, uiLocale, uiThemeBase, uiThemeId, uiThemeDirty, uiThemeList, setThemeId, setThemeColor, setThemeSpacing, setThemeFontStack, setThemeStroke, setThemeRadius, setThemeOpacity, setThemeMetric, setThemeAppearancePaint, saveTheme, deleteTheme, resetTheme, exportTheme, importTheme, themeSaveLabel, setThemeSaveLabel, controlKeybindings, controlKeybindingLabel, keybindingCaptureControlId, setKeybindingCaptureControlId, setKeybindingOverride, resetKeybindingOverride, locks, mergePolicy, dispatchSetMergePolicy, settingsHostRef, displayHostRef, displayHost, defaultAppsHostRef, conflictsHostRef, defaultAppsHost, conflictsHost }: Pick<ReturnType<typeof useThemeAndDriverState>, "shortcuts" | "operationRevealDelay" | "operationRevealDelayBounds" | "session" | "uiTerminology" | "uiDriverId" | "uiDriverList" | "uiAppearance" | "commitUiPreference" | "noteOsCommand" | "uiLayout" | "mobile" | "dispatch" | "dockLayoutStore" | "dockUiStateStore" | "uiLocale" | "uiThemeBase" | "uiThemeId" | "uiThemeDirty" | "uiThemeList" | "setThemeId" | "setThemeColor" | "setThemeSpacing" | "setThemeFontStack" | "setThemeStroke" | "setThemeRadius" | "setThemeOpacity" | "setThemeMetric" | "setThemeAppearancePaint" | "resetTheme" | "controlKeybindings" | "controlKeybindingLabel" | "locks" | "mergePolicy" | "dispatchSetMergePolicy" | "displayHostRef" | "displayHost" | "defaultAppsHostRef" | "conflictsHostRef" | "defaultAppsHost" | "conflictsHost"> & Pick<ReturnType<typeof useThemeSaveAndSettingsHostRef>, "uiDriverBase" | "uiDriverDirty" | "setDriverId" | "setDriverField" | "saveDriver" | "deleteDriver" | "driverSaveLabel" | "setDriverSaveLabel" | "saveTheme" | "deleteTheme" | "exportTheme" | "importTheme" | "themeSaveLabel" | "setThemeSaveLabel" | "keybindingCaptureControlId" | "setKeybindingCaptureControlId" | "setKeybindingOverride" | "resetKeybindingOverride" | "settingsHostRef">) {
  const product = useShellProduct();
  const settingsHost: SettingsHostApi = useMemo(
    () => ({
      appId: session?.app.id,
      appLabel: session ? appBreadcrumb(resolveAppBreadcrumb(session.app, uiTerminology, uiLocale)) : undefined,
      controllerId: session?.app.controllerId,
      pluginId: session?.pluginId,
      offers: (id) => productOffersV1(product, id),
      driverId: uiDriverId,
      driver: uiDriverBase,
      driverDirty: uiDriverDirty,
      drivers: uiDriverList,
      setDriverId,
      setDriverField,
      saveDriver,
      deleteDriver,
      driverSaveLabel,
      setDriverSaveLabel,
      appearance: uiAppearance,
      setAppearance: (value: string) => {
        commitUiPreference(setAppearance(value as ElementsSurfaceAppearance));
        noteOsCommand("os.setAppearance", { appearance: value });
      },
      layout: uiLayout,
      setLayout: (value: UiChromeLayout) => {
        commitUiPreference(setLayout(value));
        noteOsCommand("os.setLayout", { layout: value });
      },
      mobileActive: mobile,
      onResetDock: () => {
        dispatch({ type: "RESET_DOCK" });
        dockLayoutStore.reset();
        dockUiStateStore.reset();
        noteOsCommand("os.resetDock");
      },
      locale: uiLocale,
      setLocale: (value: UiLocale) => {
        commitUiPreference(setLocale(value));
        noteOsCommand("os.setLocale", { locale: value });
      },
      terminology: uiTerminology,
      setTerminology: (value: string) => {
        commitUiPreference(setTerminology(value));
        noteOsCommand("os.setTerminology", { terminology: value });
      },
      terminologies: [UI_TERMINOLOGY_NATIVE, ...(session?.app.terminologies ?? [])],
      ...(operationRevealDelayBounds === undefined
        ? {}
        : {
            operationRevealDelay: {
              value: operationRevealDelay,
              bounds: operationRevealDelayBounds,
              set: (value: number | null) => commitUiPreference(setOperationRevealDelay(value)),
            },
          }),
      theme: uiThemeBase,
      themeId: uiThemeId,
      themeDirty: uiThemeDirty,
      themes: uiThemeList,
      setThemeId,
      setThemeColor,
      setThemeSpacing,
      setThemeFontStack,
      setThemeStroke,
      setThemeRadius,
      setThemeOpacity,
      setThemeMetric,
      setThemeAppearancePaint,
      saveTheme,
      deleteTheme,
      resetTheme,
      exportTheme,
      importTheme,
      themeSaveLabel,
      setThemeSaveLabel,
      controlKeybindingLabel,
      shortcuts,
      keybindingCaptureControlId,
      setKeybindingCaptureControlId,
      setKeybindingOverride,
      resetKeybindingOverride,
      locks,
      mergePolicy,
      setMergePolicy: dispatchSetMergePolicy,
    }),
    [
      session,
      product,
      dockLayoutStore,
      uiDriverId,
      uiDriverBase,
      uiDriverDirty,
      uiDriverList,
      setDriverId,
      setDriverField,
      saveDriver,
      deleteDriver,
      driverSaveLabel,
      setDriverSaveLabel,
      controlKeybindings,
      controlKeybindingLabel,
      shortcuts,
      keybindingCaptureControlId,
      setKeybindingOverride,
      resetKeybindingOverride,
      uiAppearance,
      uiLayout,
      mobile,
      uiLocale,
      uiTerminology,
      operationRevealDelay,
      operationRevealDelayBounds,
      uiThemeBase,
      uiThemeId,
      uiThemeDirty,
      uiThemeList,
      locks,
      setThemeId,
      setThemeColor,
      setThemeSpacing,
      setThemeFontStack,
      setThemeStroke,
      setThemeRadius,
      setThemeOpacity,
      setThemeMetric,
      setThemeAppearancePaint,
      saveTheme,
      deleteTheme,
      resetTheme,
      exportTheme,
      importTheme,
      themeSaveLabel,
      setThemeSaveLabel,
      noteOsCommand,
      commitUiPreference,
      mergePolicy,
      dispatchSetMergePolicy,
    ],
  );
  settingsHostRef.current = settingsHost;

  const frameworkDisplayTabs = useMemo(() => createFrameworkDisplayPanelTabs(() => displayHostRef.current), [displayHost, uiLocale]);
  const frameworkSettingsTab = useMemo(
    () => createFrameworkSettingsPanelTab(() => settingsHostRef.current, () => defaultAppsHostRef.current, () => conflictsHostRef.current),
    [settingsHost, defaultAppsHost, conflictsHost],
  );

  return { frameworkDisplayTabs, frameworkSettingsTab };
}

/** 🏪 Builds the app extension panel and the framework task manager tab. */
export function useExtensionsAndTaskManager({ canManageExtensions, loadedPlugins, pluginStatusById, session, catalog, extensionLedger, uninstallExtension, setExtensionEnabled, uiLocale, uiTerminology, agentBridge, onActionStable, pluginInstallAbortsRef, uiLocaleRef, installingPluginIds, toolRunPanelNode, focusedProgram }: Pick<ReturnType<typeof useThemeAndDriverState>, "loadedPlugins" | "pluginStatusById" | "session" | "catalog" | "extensionLedger" | "uninstallExtension" | "setExtensionEnabled" | "uiLocale" | "uiTerminology" | "agentBridge" | "onActionStable" | "pluginInstallAbortsRef" | "uiLocaleRef" | "installingPluginIds" | "toolRunPanelNode" | "focusedProgram"> & Readonly<{ canManageExtensions: boolean }>) {
  const frameworkExtensionsTab = useMemo(() => {
    const byId = new Map<string, MarketplaceExtensionEntry>();
    for (const target of catalog.extensions) {
      const ledger = extensionLedger.find((entry) => entry.extensionId === target.pluginId);
      const loadedEntry = loadedPlugins.find((candidate) => candidate.handle.pluginId === target.pluginId);
      byId.set(target.pluginId, {
        extensionId: target.pluginId,
        label: loadedEntry ? resolveManifestLabel(loadedEntry.manifest.label, uiTerminology, uiLocale) : target.pluginId,
        version: ledger?.version ?? loadedEntry?.manifest.version,
        extendsHost: ledger?.extendsHost ?? target.extends ?? "unscoped",
        enabled: ledger?.enabled ?? false,
        status: pluginStatusById[target.pluginId] ?? (ledger ? "loaded" : "available"),
      });
    }
    for (const ledger of extensionLedger) {
      if (byId.has(ledger.extensionId)) continue;
      const loadedEntry = loadedPlugins.find((candidate) => candidate.handle.pluginId === ledger.extensionId);
      byId.set(ledger.extensionId, {
        extensionId: ledger.extensionId,
        label: loadedEntry ? resolveManifestLabel(loadedEntry.manifest.label, uiTerminology, uiLocale) : ledger.extensionId,
        version: ledger.version,
        extendsHost: ledger.extendsHost,
        enabled: ledger.enabled,
        status: pluginStatusById[ledger.extensionId] ?? "loaded",
      });
    }
    return createAppExtensionsPanelTab(session?.pluginId, {
      extensions: [...byId.values()],
      setExtensionEnabled,
      ...(canManageExtensions ? { extensionManagement: { remove: uninstallExtension } } : {}),
    });
  }, [catalog, extensionLedger, loadedPlugins, pluginStatusById, session?.pluginId, canManageExtensions, uninstallExtension, setExtensionEnabled, uiTerminology, uiLocale]);
  const frameworkChatTab = useMemo(
    () => createFrameworkChatPanelTab(() => <AgentChatPanel status={agentBridge.status} presence={agentBridge.presence} versionMismatch={agentBridge.versionMismatch} conversation={agentBridge.conversation} onSendMessage={agentBridge.sendAgentMessage} onCancelToolCall={agentBridge.cancelToolCall} onResolveApproval={agentBridge.resolveApproval} />),
    [agentBridge.presence, agentBridge.status, agentBridge.versionMismatch, agentBridge.conversation, agentBridge.sendAgentMessage, agentBridge.cancelToolCall, uiLocale],
  );
  /** 🧵️ The `os.task-manager` window — the one central progress + cancel surface: every spawned plugin job
   * (the plugin runtime's own ledger), every plugin installation and every agent tool call still running,
   * each cancellable, above the actor table of the runtime this tab's plugins actually run on. The window
   * reads through stable `sources`, so a job advancing re-renders the window, never the dock. */
  const taskManagerShellTasksRef = useRef<readonly TaskManagerTaskV1[]>([]);
  const taskManagerListenersRef = useRef(new Set<() => void>());
  const taskManagerTasksCacheRef = useRef<{ readonly jobs: readonly SpawnedJobRowV1[]; readonly exports: readonly VideoRenderJobRow[]; readonly icons: readonly IconExportRow[]; readonly shell: readonly TaskManagerTaskV1[]; readonly transfers: readonly TaskManagerTaskV1[]; readonly operations: ReturnType<typeof operationTasksSnapshotV1>; readonly tasks: readonly TaskManagerTaskV1[] } | null>(null);
  const documentTransferFlightRef = useRef(false);
  const documentTransfersRef = useRef(new Map<string, { readonly transfer: TaskManagerDocumentTransferV1; readonly abort: AbortController }>());
  const documentTransferTasksRef = useRef<readonly TaskManagerTaskV1[]>([]);
  const installStartedAtRef = useRef(new Map<string, number>());
  const toolRunStartedAtRef = useRef(new Map<string, number>());
  const toolRunControlsRef = useRef(new Map<string, { readonly pause: ToolRunPanelControlV1 | null; readonly resume: ToolRunPanelControlV1 | null; readonly abort: ToolRunPanelControlV1 | null }>());
  const fireToolRunControl = (task: TaskManagerTaskV1, control: "pause" | "resume" | "abort"): void => {
    const owned = toolRunControlsRef.current.get(task.id)?.[control];
    if (owned && !owned.disabled) void onActionStable(actionBindingToActionDescriptor(owned.binding));
  };
  const taskManagerCancelRef = useRef<(task: TaskManagerTaskV1) => void>(() => undefined);
  taskManagerCancelRef.current = (task) => {
    if (task.lane === "job") cancelSpawnedJobV1(task.id.slice("job:".length));
    else if (task.lane === "activation") pluginInstallAbortsRef.current.get(task.id.slice("install:".length))?.abort();
    else if (task.lane === "toolRun") fireToolRunControl(task, "abort");
    else if (task.lane === "operation") cancelOperationTaskV1(task.id);
    else if (task.lane === "documentTransfer" || task.lane === "documentExport") documentTransfersRef.current.get(task.id.slice("documentTransfer:".length))?.abort.abort();
    else if (task.lane === "export") { if (!cancelIconExport(task.id)) cancelVideoRenderExportV1(task.id); }
    else agentBridge.cancelToolCall(task.id.slice("tool:".length));
  };
  const documentExportBandSource = useMemo<DocumentExportBandSource>(() => ({
    subscribe: (listener) => {
      const listeners = taskManagerListenersRef.current;
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    snapshot: () => documentTransferTasksRef.current,
    cancel: (task) => taskManagerCancelRef.current(task),
  }), []);
  const taskManagerSuspendRef = useRef<(task: TaskManagerTaskV1, suspend: boolean) => void>(() => undefined);
  taskManagerSuspendRef.current = (task, suspend) => {
    if (task.lane === "toolRun") fireToolRunControl(task, suspend ? "pause" : "resume");
  };
  const taskManagerSources = useMemo((): TaskManagerSourcesV1 => ({
    registry: pluginRuntimeActivationRegistryV1,
    tasks: () => {
      const jobs = spawnedJobsSnapshotV1();
      const exports = videoRenderExportJobsSnapshotV1();
      const icons = iconExportJobsSnapshot();
      const shell = taskManagerShellTasksRef.current;
      const transfers = documentTransferTasksRef.current;
      const operations = operationTasksSnapshotV1();
      const cached = taskManagerTasksCacheRef.current;
      if (cached && cached.jobs === jobs && cached.exports === exports && cached.icons === icons && cached.shell === shell && cached.transfers === transfers && cached.operations === operations) return cached.tasks;
      const tasks = [...spawnedJobTasksV1(jobs), ...videoRenderExportTasksV1(exports, uiLocaleRef.current), ...iconRenderExportTasksV1(icons, uiLocaleRef.current), ...shell, ...transfers, ...operationTasksV1(operations)];
      taskManagerTasksCacheRef.current = { jobs, exports, icons, shell, transfers, operations, tasks };
      return tasks;
    },
    subscribe: (listener) => {
      taskManagerListenersRef.current.add(listener);
      const unsubscribeJobs = subscribeSpawnedJobsV1(listener);
      const unsubscribeExports = subscribeVideoRenderExportJobsV1(listener);
      const unsubscribeIcons = subscribeIconExportJobs(listener);
      const unsubscribeOperations = subscribeOperationTasksV1(listener);
      return () => {
        taskManagerListenersRef.current.delete(listener);
        unsubscribeJobs();
        unsubscribeExports();
        unsubscribeIcons();
        unsubscribeOperations();
      };
    },
    cancel: (task) => taskManagerCancelRef.current(task),
    suspend: (task) => taskManagerSuspendRef.current(task, true),
    resume: (task) => taskManagerSuspendRef.current(task, false),
  }), []);
  useEffect(() => {
    const startedAt = installStartedAtRef.current;
    for (const pluginId of [...startedAt.keys()]) if (!installingPluginIds.includes(pluginId)) startedAt.delete(pluginId);
    for (const pluginId of installingPluginIds) if (!startedAt.has(pluginId)) startedAt.set(pluginId, Date.now());
    const runs = toolRunPanelTasksV1(toolRunPanelNode);
    const program = { pluginId: focusedProgram?.pluginId ?? "", spawnedId: focusedProgram?.spawnedId ?? "" };
    const runIds = new Set(runs.map((run) => taskManagerToolRunIdV1(program.spawnedId, run.run)));
    const runStartedAt = toolRunStartedAtRef.current;
    for (const id of [...runStartedAt.keys()]) if (!runIds.has(id)) runStartedAt.delete(id);
    for (const id of runIds) if (!runStartedAt.has(id)) runStartedAt.set(id, Date.now());
    toolRunControlsRef.current = new Map(runs.map((run) => [taskManagerToolRunIdV1(program.spawnedId, run.run), { pause: run.pause, resume: run.resume, abort: run.abort }] as const));
    const toolRuns = toolRunTasksV1(runs.map((run) => ({ run: run.run, label: run.label, completed: run.completed, total: run.total, valueText: run.valueText, paused: run.pause === null })), program, runStartedAt);
    taskManagerShellTasksRef.current = [...installTasksV1(installingPluginIds, startedAt), ...toolCallTasksV1(agentBridge.conversation), ...toolRuns];
    for (const listener of [...taskManagerListenersRef.current]) listener();
  }, [agentBridge.conversation, installingPluginIds, toolRunPanelNode, focusedProgram?.pluginId, focusedProgram?.spawnedId]);
  const frameworkTaskManagerTab = useMemo(() => createFrameworkTaskManagerPanelTab(() => <TaskManagerWindow sources={taskManagerSources} />), [taskManagerSources, uiLocale]);
  return { frameworkExtensionsTab, frameworkChatTab, taskManagerListenersRef, documentTransfersRef, documentTransferFlightRef, documentTransferTasksRef, documentExportBandSource, frameworkTaskManagerTab };
}
