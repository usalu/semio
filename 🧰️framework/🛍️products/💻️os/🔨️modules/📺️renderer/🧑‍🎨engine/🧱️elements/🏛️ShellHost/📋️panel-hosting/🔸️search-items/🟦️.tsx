import { ellipsisLabelV1 } from "../../../🛠️ShellHelpers/➕️ellipsis-label/🟦️.ts";
import type { WindowMenuActions } from "../menu-actions.ts";
import { useShellScope } from "@semio-tech/ui-react";
/** 🔸️ The search items phase of usePanelHosting. */
import { useMemo, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { disabledWhileLoadingV1 } from "../../🔀️document-switch/⛔️loading/🟦️.ts";
import { DOCUMENT_SWITCH_CONTRACT_V1 } from "../../🔀️document-switch/🟦️.ts";
import { type AppDefinition, type LocalizedLabel, historyNotice, FOCUS_WINDOW_ACTION_ID, FOCUS_WINDOW_ARG_KIND, panelTabKindId } from "@semio-tech/framework";
import { Icon } from "@semio-tech/ui-react";
import { FRAMEWORK_CATEGORY_COMMAND_ID } from "../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { appBreadcrumb, flattenPanelTabLeaves, resolveArtifactByAppId } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { commandAddressKey, isOsCommandAddress, commandCategoryLabel, commandKeybindingChords, detectCommandPlatform } from "../../../🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import { actionDescriptionText, resolveAppLabel, resolveManifestLabel, resolvePanelTabLabel, ribbonParentLabel, shellLabel } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { actionRequiresStagedForm } from "../../../🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx";
import { type UISearchItem } from "../../../🔎️ShellSearch/🟦️.tsx";
import { documentsForShellV1 } from "../../../📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import type { useBrandState } from "../🔶️brand/🟦️.tsx";
import { declaredLabelWordsV1 } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";

/** 🔹 Builds searchItems of usePanelHosting. */
export function useSearchItems({ windowMenu, keysByActionId, session, appLabelsOverlay, uiTerminology, uiLocale, onAction, dispatch, resolvedCommands, mobile, onCommand, hostMode, panel, spacePrograms, loadedPlugins, spawnProgram, hostControllerId, activeWindowId, focusedApp, historyUndoBlock, historyRedoBlock }: { readonly windowMenu: WindowMenuActions; readonly focusedApp?: AppDefinition | null; readonly historyUndoBlock: string | null; readonly historyRedoBlock: string | null } & Pick<ReturnType<typeof useBrandState>, "session" | "appLabelsOverlay" | "uiTerminology" | "uiLocale" | "onAction" | "dispatch" | "resolvedCommands" | "mobile" | "onCommand" | "hostMode" | "panel" | "spacePrograms" | "loadedPlugins" | "spawnProgram" | "hostControllerId" | "activeWindowId"> & { readonly keysByActionId: ReadonlyMap<string, string> }) {
  const { documentLibraryMenuEntriesV1, openingStateV1 } = documentsForShellV1(useShellScope().rootRef);
  const loading = useSyncExternalStore(openingStateV1.subscribe, openingStateV1.active, openingStateV1.active);
  type ScopedItem = UISearchItem & { readonly ownerWindowId?: string; readonly commandId?: string };
  const commandSearchItems = useMemo(() => {
    if (!session) return [];
    const items: ScopedItem[] = [];
    for (const tab of flattenPanelTabLeaves(session.app.panelTabs)) {
      const tabId = panelTabKindId(tab.kind);
      items.push({
        id: `panel.${tabId}`,
        label: resolvePanelTabLabel(appLabelsOverlay, tabId, resolveManifestLabel(tab.label as LocalizedLabel | string, uiTerminology, uiLocale)),
        category: shellLabel("ui.search.category.panels"),
        menu: { category: "panels" },
        icon: <Icon icon="panel-left" size="small" />,
        onSelect: () => onAction({ controllerId: session.app.controllerId, action: "setActivePanelTab", args: { tabId } }),
      });
    }
    const windowApp = focusedApp ?? session.app;
    for (const kind of windowApp.windowKinds) {
      items.push({
        id: `window.${kind.id}`,
        label: resolveAppLabel(appLabelsOverlay, "windowKind", kind.id, resolveManifestLabel(kind.label as LocalizedLabel | string, uiTerminology, uiLocale)),
        category: shellLabel("ui.search.category.windows"),
        menu: { category: "windows" },
        icon: <Icon icon="app-window" size="small" />,
        onSelect: () => onAction({ controllerId: windowApp.controllerId, action: FOCUS_WINDOW_ACTION_ID, args: { [FOCUS_WINDOW_ARG_KIND]: kind.id } }),
      });
    }
    for (const { definition, address } of resolvedCommands) {
      if (!definition.inPalette) continue;
      const argCarrying = actionRequiresStagedForm(definition);
      items.push({
        id: `command.${commandAddressKey(address).replaceAll(":", ".")}`,
        commandId: definition.id,
        words: declaredLabelWordsV1(definition.label),
        label: (() => { const resolved = resolveManifestLabel(definition.label as LocalizedLabel | string, uiTerminology, uiLocale); return argCarrying ? ellipsisLabelV1(resolved) : resolved; })(),
        description: [actionDescriptionText(definition, uiTerminology, uiLocale), commandKeybindingChords(definition, detectCommandPlatform(typeof navigator !== "undefined" ? `${navigator.platform} ${navigator.userAgent}` : "")).join(",")].filter((part) => part !== undefined && part !== "").join(" · ") || undefined,
        category: commandCategoryLabel(definition.category),
        menu: { category: definition.category, controlId: definition.id, shortcut: commandKeybindingChords(definition, detectCommandPlatform(typeof navigator !== "undefined" ? `${navigator.platform} ${navigator.userAgent}` : "")).join(",") || undefined },
        onSelect: () => {
          if (argCarrying) {
            const commandPath = [FRAMEWORK_CATEGORY_COMMAND_ID, `command.category.${definition.category}`];
            if (mobile) {
              dispatch({ type: "SET_MOBILE_PANEL_VISIBLE", value: true });
              dispatch({ type: "SET_MOBILE_PANEL_PATH", value: commandPath });
            } else {
              dispatch({ type: "SET_PANEL_VISIBLE", anchor: "bottom-middle", value: true });
              dispatch({ type: "SET_PANEL_PATH", anchor: "bottom-middle", value: commandPath });
            }
            dispatch({ type: "SET_COMMAND_EXPANDED", value: commandAddressKey(address) });
            dispatch({ type: "SET_SEARCH_OPEN", value: false });
            return;
          }
          onCommand(address);
        },
      });
    }
    const commandIds = new Set(resolvedCommands.map(({ definition }) => definition.id));
    for (const [windowId, definitions] of windowMenu.actions) {
      for (const definition of definitions) {
        if (commandIds.has(definition.id)) continue;
        const argCarrying = actionRequiresStagedForm(definition);
        const label = resolveAppLabel(appLabelsOverlay, "action", definition.id, resolveManifestLabel(definition.label as LocalizedLabel | string, uiTerminology, uiLocale));
        const category = definition.category ?? "actions";
        items.push({
          id: `window-action.${definition.id}`,
          ownerWindowId: windowId,
          words: declaredLabelWordsV1(definition.label),
          label: argCarrying ? ellipsisLabelV1(label) : label,
          description: actionDescriptionText(definition, uiTerminology, uiLocale),
          category: ribbonParentLabel(category) ?? category,
          menu: { category, controlId: definition.id, shortcut: keysByActionId.get(definition.id) },
          onSelect: () => windowMenu.select(windowId, definition.id, "search"),
        });
      }
    }
    if (hostMode && panel) {
      const spawnEntryCounts = new Map<string, number>();
      for (const program of spacePrograms) {
        const seen = spawnEntryCounts.get(program.pluginId) ?? 0;
        spawnEntryCounts.set(program.pluginId, seen + 1);
        items.push({
          id: seen === 0 ? `spawn.${program.pluginId}` : `spawn.${program.pluginId}.${program.appId}`,
          label: `${shellLabel("ui.palette.spawnPrefix")} ${appBreadcrumb(resolveArtifactByAppId(loadedPlugins, program.appId, program.breadcrumb, uiTerminology, uiLocale))}`,
          description: `${program.pluginId} · ${program.appId}`,
          category: shellLabel("ui.search.category.catalogue"),
          onSelect: () => void spawnProgram(program),
        });
      }
      items.push(
        {
          id: "studio.undo",
          label: shellLabel("ui.palette.undo"),
          category: shellLabel("ui.search.category.hostApp"),
          menu: { category: "history" },
          icon: <Icon icon="undo-2" size="small" />,
          onSelect: () => onAction({ controllerId: hostControllerId ?? "", action: "undo" }),
        },
        {
          id: "studio.redo",
          label: shellLabel("ui.palette.redo"),
          category: shellLabel("ui.search.category.hostApp"),
          menu: { category: "history" },
          icon: <Icon icon="redo-2" size="small" />,
          onSelect: () => onAction({ controllerId: hostControllerId ?? "", action: "redo" }),
        },
        {
          id: "studio.home",
          label: shellLabel("ui.palette.goHome"),
          category: shellLabel("ui.search.category.navigation"),
          menu: { category: "general" },
          onSelect: () => onAction({ controllerId: hostControllerId ?? "", action: "goHome" }),
        },
      );
    }
    items.push(...documentLibraryMenuEntriesV1(uiLocale).map(({ category, ...entry }) => ({ ...entry, category: shellLabel("ui.search.category.hostApp"), menu: { category } })));
    return items.map((item): ScopedItem => {
      const block = item.menu?.controlId === "undo" ? historyUndoBlock : item.menu?.controlId === "redo" ? historyRedoBlock : null;
      const notice = block === null ? undefined : historyNotice(block);
      return notice === undefined ? item : { ...item, disabled: true, reason: notice[uiLocale] };
    });
  }, [keysByActionId, historyUndoBlock, historyRedoBlock, windowMenu, dispatch, spawnProgram, appLabelsOverlay, focusedApp, loadedPlugins, mobile, onAction, onCommand, panel, resolvedCommands, session, spacePrograms, hostMode, uiLocale, uiTerminology, hostControllerId]);
  const searchItems = useMemo(() => disabledWhileLoadingV1(commandSearchItems.filter(item => item.ownerWindowId === undefined || item.ownerWindowId === activeWindowId), loading, (item) => {
    if (item.id.startsWith("window-action.") || item.id === "studio.undo" || item.id === "studio.redo") return true;
    const command = item.commandId === undefined ? undefined : resolvedCommands.find(({ definition }) => definition.id === item.commandId);
    return command !== undefined && !isOsCommandAddress(command.address) && !Object.hasOwn(DOCUMENT_SWITCH_CONTRACT_V1.keptChoices, command.definition.id);
  }, uiLocale === "de" ? "de" : "en"), [commandSearchItems, activeWindowId, loading, resolvedCommands, uiLocale]);
  return { searchItems, commandSearchItems };
}
