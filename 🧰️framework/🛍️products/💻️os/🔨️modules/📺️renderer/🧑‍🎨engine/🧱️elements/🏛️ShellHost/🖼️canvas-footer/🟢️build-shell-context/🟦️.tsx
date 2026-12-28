/** 🟢️ The build shell context phase of useCanvasAndFooter. */
import { useCallback, useEffect } from "../../../⚛️react-port/🟦️.ts";
import { type ContextMenuItemSpec, type LocalizedLabel, organizeContextMenu } from "@semio-tech/framework";
import { type ContextMenuItem, formatKeybindingShortcut, isContextMenuPointerTarget } from "@semio-tech/ui-react";
import { mapContextMenuSpecs } from "../../../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { actionCategoryId } from "../../../🛠️ShellHelpers/🪟️window-panes/🟦️.tsx";
import { actionRequiresStagedForm } from "../../../🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx";
import { openArtifactWithText, resolveAppLabel, resolveManifestLabel, shellLabel } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import type { buildPluginFilterState } from "../🔶️plugin-filter/🟦️.tsx";
import type { WindowMenuActions } from "../../📋️panel-hosting/menu-actions.ts";
import { editorTargetWindowId } from "../../../⌨️editor-input/🟦️.ts";
import { FRAMEWORK_SETTINGS_DEFAULT_APPS_TAB_ID, FRAMEWORK_SETTINGS_PANEL_ID } from "../../../📌️ChromePanels/🆔️panel-ids/🟦️.ts";

/** 🖱️ A pane owns its fallback menu. Empty shell chrome uses the active pane. */
export function useBuildShellContext({ session, activeWindowId, appLabelsOverlay, uiTerminology, uiLocale, keysByActionId, hasOpenArtifactSurfaces, windowMenu, scope, dispatch, setShellContextMenu }: Pick<ReturnType<typeof buildPluginFilterState>, "session" | "activeWindowId" | "appLabelsOverlay" | "uiTerminology" | "uiLocale" | "keysByActionId" | "hasOpenArtifactSurfaces" | "scope" | "dispatch" | "setShellContextMenu"> & { readonly windowMenu: WindowMenuActions }) {
  const buildShellContextMenuItems = useCallback((sourceWindowId?: string | null): ContextMenuItem[] => {
    if (!session) return [];
    const windowId = sourceWindowId ?? activeWindowId;
    const specs: ContextMenuItemSpec[] = [];
    const categoryByActionId = new Map<string, string>();
    for (const action of windowId ? windowMenu.actions.get(windowId) ?? [] : []) {
      const argCarrying = actionRequiresStagedForm(action);
      categoryByActionId.set(action.id, actionCategoryId(action));
      specs.push({
        id: `shell-menu.action.${action.id}`,
        label: resolveAppLabel(appLabelsOverlay, "action", action.id, resolveManifestLabel(action.label as LocalizedLabel | string, uiTerminology, uiLocale)) + (argCarrying ? "…" : ""),
        icon: action.iconId,
        shortcut: formatKeybindingShortcut(action.keys ?? keysByActionId.get(action.id) ?? "") || undefined,
        destructive: action.kind === "mutation" && action.id.toLowerCase().includes("delete"),
        action: action.id,
      });
    }
    if (specs.length > 0) specs.push({ id: "shell-menu.separator", separator: true });
    if (hasOpenArtifactSurfaces) {
      specs.push({ id: "shell.openArtifactWith", label: openArtifactWithText(uiLocale), icon: "app-window", action: "shell.openArtifactWith" });
    }
    specs.push({
      id: "shell.openPalette",
      label: shellLabel("ui.search.toggle"),
      icon: "search",
      action: "shell.openPalette",
    });
    const organized = organizeContextMenu(specs, (id) => categoryByActionId.get(id));
    return mapContextMenuSpecs(organized, (action, args) => {
      if (action === "shell.openPalette") dispatch({ type: "SET_SEARCH_OPEN", value: true });
      else if (action === "shell.openArtifactWith") {
        dispatch({ type: "SET_OPEN_WITH_FOCUS_ROLE", value: null });
        dispatch({ type: "SET_PANEL_PATH", anchor: "bottom-right", value: [FRAMEWORK_SETTINGS_PANEL_ID, FRAMEWORK_SETTINGS_DEFAULT_APPS_TAB_ID] });
        dispatch({ type: "SET_PANEL_VISIBLE", anchor: "bottom-right", value: true });
      } else if (windowId) windowMenu.select(windowId, action, "context", args);
    }, keysByActionId);
  }, [session, activeWindowId, appLabelsOverlay, keysByActionId, windowMenu, dispatch, uiTerminology, uiLocale, hasOpenArtifactSurfaces]);

  useEffect(() => {
    const root = scope.rootRef.current;
    if (!root) return;
    const handleContextMenu = (event: MouseEvent) => {
      if (event.defaultPrevented || isContextMenuPointerTarget(event.target)) return;
      if (!(event.target instanceof Element) || event.target.closest("[data-shell-id]") !== root) return;
      const items = buildShellContextMenuItems(editorTargetWindowId(event.target));
      if (!items.length) return;
      event.preventDefault();
      setShellContextMenu({ x: event.clientX, y: event.clientY, items });
    };
    root.addEventListener("contextmenu", handleContextMenu);
    return () => root.removeEventListener("contextmenu", handleContextMenu);
  }, [scope.rootRef, buildShellContextMenuItems, setShellContextMenu]);
  return { buildShellContextMenuItems };
}
