/** 🔸️ The search items phase of usePanelHosting. */
import { useMemo } from "../../../⚛️react-port/🟦️.ts";
import { type AppDefinition, type LocalizedLabel, historyNotice, FOCUS_WINDOW_ACTION_ID, FOCUS_WINDOW_ARG_KIND, panelTabKindId, resolveWindowActions } from "@semio-tech/framework";
import { Icon } from "@semio-tech/ui-react";
import { FRAMEWORK_CATEGORY_COMMAND_ID } from "../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { appBreadcrumb, flattenPanelTabLeaves, resolveArtifactByAppId } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { commandAddressKey, commandCategoryLabel, commandKeybindingChords, detectCommandPlatform } from "../../../🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import { actionDescriptionText, resolveAppLabel, resolveManifestLabel, resolvePanelTabLabel, ribbonParentLabel, shellLabel } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { actionRequiresStagedForm } from "../../../🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx";
import { type UISearchItem } from "../../../🔎️ShellSearch/🟦️.tsx";
import { documentLibraryMenuEntriesV1 } from "../../../📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import type { useBrandState } from "../🔶️brand/🟦️.tsx";
import { declaredLabelWordsV1 } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";

/** 🔹 Builds searchItems of usePanelHosting. */
export function useSearchItems({ keysByActionId, session, appLabelsOverlay, uiTerminology, uiLocale, onAction, dispatch, resolvedCommands, mobile, onCommand, hostMode, panel, spacePrograms, loadedPlugins, spawnProgram, hostControllerId, activeWindowId, focusedApp, historyUndoBlock, historyRedoBlock }: { readonly focusedApp?: AppDefinition | null; readonly historyUndoBlock: string | null; readonly historyRedoBlock: string | null } & Pick<ReturnType<typeof useBrandState>, "session" | "appLabelsOverlay" | "uiTerminology" | "uiLocale" | "onAction" | "dispatch" | "resolvedCommands" | "mobile" | "onCommand" | "hostMode" | "panel" | "spacePrograms" | "loadedPlugins" | "spawnProgram" | "hostControllerId" | "activeWindowId"> & { readonly keysByActionId: ReadonlyMap<string, string> }) {
  const searchItems = useMemo(() => {
    if (!session) return [];
    const items: UISearchItem[] = [];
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
        words: declaredLabelWordsV1(definition.label),
        label: (() => { const resolved = resolveManifestLabel(definition.label as LocalizedLabel | string, uiTerminology, uiLocale); return argCarrying ? `${resolved}…` : resolved; })(),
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
    const offeredActionIds = new Set<string>();
    for (const kind of session.app.windowKinds) {
      for (const definition of resolveWindowActions(session.app, kind)) {
        if (!definition.inPalette || commandIds.has(definition.id) || offeredActionIds.has(definition.id)) continue;
        offeredActionIds.add(definition.id);
        const owner = session.app.windowKinds.find((candidate) => candidate.id === activeWindowId && resolveWindowActions(session.app, candidate).some((action) => action.id === definition.id)) ?? kind;
        const argCarrying = actionRequiresStagedForm(definition);
        const label = resolveAppLabel(appLabelsOverlay, "action", definition.id, resolveManifestLabel(definition.label as LocalizedLabel | string, uiTerminology, uiLocale));
        const category = definition.category ?? (definition.kind === "history" ? "history" : "actions");
        items.push({
          id: `window-action.${definition.id}`,
          words: declaredLabelWordsV1(definition.label),
          label: argCarrying ? `${label}…` : label,
          description: actionDescriptionText(definition, uiTerminology, uiLocale),
          category: ribbonParentLabel(category) ?? category,
          menu: { category, controlId: definition.id, shortcut: keysByActionId.get(definition.id) },
          onSelect: () => {
            dispatch({ type: "SET_SEARCH_OPEN", value: false });
            dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: owner.id });
            if (argCarrying) {
              dispatch({ type: "SET_ACTION_PANE_FOLDED", windowId: owner.id, value: false });
              dispatch({ type: "SET_ACTION_PANE_EXPANDED", windowId: owner.id, value: definition.id });
              return;
            }
            onAction({ controllerId: session.app.controllerId, action: definition.id, args: { windowId: owner.id } });
          },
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
    return items.map((item): UISearchItem => {
      const block = item.menu?.controlId === "undo" ? historyUndoBlock : item.menu?.controlId === "redo" ? historyRedoBlock : null;
      const notice = block === null ? undefined : historyNotice(block);
      return notice === undefined ? item : { ...item, disabled: true, reason: notice[uiLocale] };
    });
  }, [keysByActionId, historyUndoBlock, historyRedoBlock, activeWindowId, appLabelsOverlay, focusedApp, loadedPlugins, mobile, onAction, onCommand, panel, resolvedCommands, session, spacePrograms, hostMode, uiLocale, uiTerminology, hostControllerId]);
  return { searchItems };
}
