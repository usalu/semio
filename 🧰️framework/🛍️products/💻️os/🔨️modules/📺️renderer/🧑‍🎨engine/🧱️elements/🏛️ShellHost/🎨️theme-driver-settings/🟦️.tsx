import type { ShellCoreAfterArtifactOpening } from "../📬️artifact-opening/🟦️.ts";
import { useThemeAndDriverState, useThemeSaveAndSettingsHostRef } from "./🎨️theme-and-driver-state/🟦️.tsx";
import { useExtensionsAndTaskManager, useSettingsHost } from "./🛍️settings-and-marketplace-hosts/🟦️.tsx";
import { catalogPluginRegistryEntries } from "@semio-tech/framework";
import { createPluginGroupsPanelTab, type PluginGroupEntry } from "../../📌️ChromePanels/🏪️marketplace-panel/🟦️.tsx";
import { useMemo } from "../../⚛️react-port/🟦️.ts";
import { mergeDiscoveredGroupEntries, pluginGroupEntries } from "../🚀️plugin-lifecycle/group-entries.ts";

export type ShellCoreAfterThemeDriverSettings = ShellCoreAfterArtifactOpening & ReturnType<typeof useThemeDriverSettings>;
export function useThemeDriverSettings(core: ShellCoreAfterArtifactOpening) {
  const { shortcuts, operationRevealDelay, operationRevealDelayBounds, uiThemeBase, commitUiPreference, dispatch, uiThemeId, uiDriverDraft, uiDriver, noteOsCommand, uiDriverId, session, uiTerminology, uiDriverList, uiAppearance, uiLayout, mobile, dockLayoutStore, dockUiStateStore, uiLocale, uiThemeDirty, uiThemeList, setThemeId, setThemeColor, setThemeSpacing, setThemeFontStack, setThemeStroke, setThemeRadius, setThemeOpacity, setThemeMetric, setThemeAppearancePaint, resetTheme, controlKeybindings, controlKeybindingLabel, locks, mergePolicy, dispatchSetMergePolicy, displayHostRef, displayHost, defaultAppsHostRef, conflictsHostRef, defaultAppsHost, conflictsHost, loadedPlugins, pluginStatusById, catalog, extensionLedger, uninstallExtension, setExtensionEnabled, agentBridge, onActionStable, pluginInstallAbortsRef, uiLocaleRef, installingPluginIds, toolRunPanelNode, focusedProgram, keysByActionId, osCommands } = useThemeAndDriverState({ core });
  const { uiDriverBase, uiDriverDirty, setDriverId, setDriverField, saveDriver, deleteDriver, driverSaveLabel, setDriverSaveLabel, saveTheme, deleteTheme, exportTheme, importTheme, themeSaveLabel, setThemeSaveLabel, keybindingCaptureControlId, setKeybindingCaptureControlId, setKeybindingOverride, resetKeybindingOverride, settingsHostRef } = useThemeSaveAndSettingsHostRef({ uiThemeBase, commitUiPreference, dispatch, uiThemeId, uiDriverDraft, uiDriver, noteOsCommand, uiDriverId });
  const { frameworkDisplayTabs, frameworkSettingsTab } = useSettingsHost({ shortcuts, operationRevealDelay, operationRevealDelayBounds, session, uiTerminology, uiDriverId, uiDriverBase, uiDriverDirty, uiDriverList, setDriverId, setDriverField, saveDriver, deleteDriver, driverSaveLabel, setDriverSaveLabel, uiAppearance, commitUiPreference, noteOsCommand, uiLayout, mobile, dispatch, dockLayoutStore, dockUiStateStore, uiLocale, uiThemeBase, uiThemeId, uiThemeDirty, uiThemeList, setThemeId, setThemeColor, setThemeSpacing, setThemeFontStack, setThemeStroke, setThemeRadius, setThemeOpacity, setThemeMetric, setThemeAppearancePaint, saveTheme, deleteTheme, resetTheme, exportTheme, importTheme, themeSaveLabel, setThemeSaveLabel, controlKeybindings, controlKeybindingLabel, keybindingCaptureControlId, setKeybindingCaptureControlId, setKeybindingOverride, resetKeybindingOverride, locks, mergePolicy, dispatchSetMergePolicy, settingsHostRef, displayHostRef, displayHost, defaultAppsHostRef, conflictsHostRef, defaultAppsHost, conflictsHost });
  const { frameworkExtensionsTab, frameworkChatTab, taskManagerListenersRef, documentTransfersRef, documentTransferFlightRef, documentTransferTasksRef, documentExportBandSource, frameworkTaskManagerTab } = useExtensionsAndTaskManager({ canManageExtensions: core.hostPorts?.pluginDistribution?.extensionRoute !== undefined, loadedPlugins, pluginStatusById, session, catalog, extensionLedger, uninstallExtension, setExtensionEnabled, uiLocale, uiTerminology, agentBridge, onActionStable, pluginInstallAbortsRef, uiLocaleRef, installingPluginIds, toolRunPanelNode, focusedProgram });
  const settingsWithPluginGroups = useMemo(() => {
    const groups = new Map<string, PluginGroupEntry["members"][number][]>();
    const entries = pluginGroupEntries(catalogPluginRegistryEntries(catalog), mergeDiscoveredGroupEntries(core.retainedGroupEntries, core.discoveredGroupEntries), loadedPlugins, core.pluginModuleUrlByIdRef.current);
    for (const entry of entries) for (const tag of entry.tags ?? []) {
      const members = groups.get(tag) ?? [];
      members.push({ pluginId: entry.pluginId, status: pluginStatusById[entry.pluginId] ?? (loadedPlugins.some(plugin => plugin.handle.pluginId === entry.pluginId) ? "loaded" : "available") });
      groups.set(tag, members);
    }
    const groupTab = createPluginGroupsPanelTab([...groups].sort(([a], [b]) => a.localeCompare(b)).map(([tag, members]) => ({ tag, members })), (tag, action) => { void core.changePluginGroup(tag, action); }, core.groupProgress, core.cancelPluginGroup, core.groupResult, { state: core.groupRefreshState, refresh: () => { void core.refreshPluginGroups(); }, cancel: core.cancelPluginGroupRefresh });
    return { ...frameworkSettingsTab, children: [...frameworkSettingsTab.children, groupTab] };
  }, [catalog, pluginStatusById, loadedPlugins, core.retainedGroupEntries, core.discoveredGroupEntries, core.groupRefreshState, core.refreshPluginGroups, core.cancelPluginGroupRefresh, core.changePluginGroup, core.groupProgress, core.cancelPluginGroup, core.groupResult, frameworkSettingsTab, uiLocale]);
  return {
    keysByActionId, controlKeybindings, osCommands, commitUiPreference, frameworkDisplayTabs, frameworkSettingsTab: settingsWithPluginGroups,
    frameworkExtensionsTab, frameworkChatTab, taskManagerListenersRef, documentTransfersRef, documentTransferFlightRef, documentTransferTasksRef, documentExportBandSource,
    frameworkTaskManagerTab
  };
}
