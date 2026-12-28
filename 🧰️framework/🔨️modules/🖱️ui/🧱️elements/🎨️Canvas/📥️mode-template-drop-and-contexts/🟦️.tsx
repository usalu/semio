/** 📥️ The template drop, preview, shortcut and context bindings of the docking mode shell. */
import * as React from "react";
// 🧱️core: reactHostPort imported directly from 🫀️core/Ports, NOT via the barrel — this component calls
// reactHostPort.createContext/.forwardRef at module top level, which requires a non-circular import (see
// 🧱️elements/🔌️Ports/🟦️.tsx's header comment for why the barrel import caused a real bug).
import { reactHostPort } from "../../🔌️Ports/⚛️react/🟦️.ts";
import { resolveTranslationLabel } from "../../🏷️Label/🟦️.tsx";
import { type WindowLayoutDropZone, type WindowLayoutPanel, WINDOW_STACK_CORNERS, type WindowLayoutStackNode, collectWindowIds, windowIdOf } from "@semio-tech/ui-layout";
import { useControlKeybinding } from "../../../🔨️modules/🕹️control-keybinding-context/🟦️.tsx";
import { useShellScopeOptional } from "../../🐚️ShellScope/🟦️.tsx";
import { COMPOSE_WINDOW_TEMPLATE_MIME, MODE_TEMPLATE_PREVIEW_WINDOW_ID, type WindowTemplateDropPayload, endWindowTemplateDrag, onWindowTemplateDragEnd, readActiveWindowTemplateDragSession } from "../🪟️template-drag/🟦️.ts";
import { collectModeWindows, modePathEquals, modePathKey, modeStackPathOf, readModeStack } from "../🗺️layout/🟦️.ts";
import { type ModeDragState, type ModeStackDropTargets, computeModeDropZone, modeDockDragInsertTabs, modeDockOutLayout, resolveModeTabInsertPreview } from "../🎯️drop/🟦️.ts";
import { ModeDockContext, type ModeDockContextValue, ModeDockStack, type ModeRenderContext, renderModeDockNode } from "../⚓️dock/🟦️.tsx";
import type { useModeLayoutState } from "../🧭️mode-layout-state-and-sync/🟦️.tsx";
import type { useModeDragEffectsAndAxisCallbacks, useModeWindowCallbacks } from "../🖱️mode-drag-and-window-callbacks/🟦️.tsx";

/** 🧺 Builds the template drop callbacks and effects and the drag preview values. */
export function useModeTemplateDropAndPreview({ stackDropElementsRef, modeBodyRef, onTemplateDrop, clearTemplateDragPreview, setTemplateDrag, refreshDropZone, templateDrag, dragState, windowsById, dropZone, layoutState }: Pick<ReturnType<typeof useModeLayoutState>, "stackDropElementsRef" | "modeBodyRef" | "setTemplateDrag" | "templateDrag" | "dragState" | "windowsById" | "dropZone" | "layoutState"> & { readonly onTemplateDrop: ((payload: WindowTemplateDropPayload, target: WindowLayoutDropZone) => void) | undefined } & Pick<ReturnType<typeof useModeDragEffectsAndAxisCallbacks>, "clearTemplateDragPreview"> & Pick<ReturnType<typeof useModeWindowCallbacks>, "refreshDropZone">) {
  const owner = useShellScopeOptional()?.rootRef ?? modeBodyRef;
  const resolveTemplateDropZone = reactHostPort.useCallback((clientX: number, clientY: number): WindowLayoutDropZone | null => {
    const targets = new Map<string, ModeStackDropTargets>();
    stackDropElementsRef.current.forEach((elements, key) => {
      const corners: ModeStackDropTargets["corners"] = {};
      for (const corner of WINDOW_STACK_CORNERS) {
        const element = elements.corners[corner];
        if (!element) continue;
        corners[corner] = { rect: element.getBoundingClientRect(), element };
      }
      targets.set(key, {
        path: elements.path,
        corners,
        body: elements.body?.getBoundingClientRect() ?? null,
      });
    });
    const modeRect = modeBodyRef.current?.getBoundingClientRect() ?? null;
    return computeModeDropZone(clientX, clientY, targets, modeRect);
  }, []);

  const completeExternalTemplateDrop = reactHostPort.useCallback(
    (clientX: number, clientY: number, payload: WindowTemplateDropPayload): boolean => {
      if (!onTemplateDrop || typeof payload.windowKindId !== "string") {
        return false;
      }
      const zone = resolveTemplateDropZone(clientX, clientY);
      if (!zone) {
        return false;
      }
      endWindowTemplateDrag(owner);
      onTemplateDrop(payload, zone);
      return true;
    },
    [onTemplateDrop, resolveTemplateDropZone, owner],
  );

  const handleExternalTemplateDragOver = reactHostPort.useCallback(
    (event: React.DragEvent<HTMLDivElement>) => {
      if (!onTemplateDrop || !event.dataTransfer.types.includes(COMPOSE_WINDOW_TEMPLATE_MIME)) return;
      const session = readActiveWindowTemplateDragSession(owner);
      if (!session || session.pointerId !== undefined) return;
      event.preventDefault();
      event.dataTransfer.dropEffect = "copy";
      setTemplateDrag({ label: session.label, x: event.clientX, y: event.clientY });
      refreshDropZone(event.clientX, event.clientY);
    },
    [onTemplateDrop, refreshDropZone, owner],
  );

  const handleExternalTemplateDrop = reactHostPort.useCallback(
    (event: React.DragEvent<HTMLDivElement>) => {
      if (!onTemplateDrop) return;
      const session = readActiveWindowTemplateDragSession(owner);
      if (!session || session.pointerId !== undefined || !event.dataTransfer.types.includes(COMPOSE_WINDOW_TEMPLATE_MIME)) return;
      event.preventDefault();
      completeExternalTemplateDrop(event.clientX, event.clientY, session.payload);
    },
    [completeExternalTemplateDrop, onTemplateDrop, owner],
  );

  reactHostPort.useEffect(() => {
    if (!onTemplateDrop) return;
    const cancel = () => endWindowTemplateDrag(owner);
    const unsubscribe = onWindowTemplateDragEnd(owner, clearTemplateDragPreview);
    const onCancel = (event: PointerEvent) => {
      if (readActiveWindowTemplateDragSession(owner)?.pointerId === event.pointerId) cancel();
    };
    const onBlur = () => {
      if (readActiveWindowTemplateDragSession(owner)) cancel();
    };
    const onMove = (event: PointerEvent) => {
      const session = readActiveWindowTemplateDragSession(owner);
      if (!session || session.pointerId !== event.pointerId) return;
      setTemplateDrag({ label: session.label, x: event.clientX, y: event.clientY });
      refreshDropZone(event.clientX, event.clientY);
    };
    const onRelease = (event: PointerEvent) => {
      const session = readActiveWindowTemplateDragSession(owner);
      if (!session || session.pointerId !== event.pointerId) return;
      const rect = modeBodyRef.current?.getBoundingClientRect();
      if (!rect || event.clientX < rect.left || event.clientX > rect.right || event.clientY < rect.top || event.clientY > rect.bottom ||
          !completeExternalTemplateDrop(event.clientX, event.clientY, session.payload)) cancel();
    };
    window.addEventListener("pointermove", onMove, true);
    window.addEventListener("pointerup", onRelease, true);
    window.addEventListener("pointercancel", onCancel, true);
    window.addEventListener("blur", onBlur);
    return () => {
      unsubscribe();
      window.removeEventListener("pointermove", onMove, true);
      window.removeEventListener("pointerup", onRelease, true);
      window.removeEventListener("pointercancel", onCancel, true);
      window.removeEventListener("blur", onBlur);
    };
  }, [clearTemplateDragPreview, completeExternalTemplateDrop, modeBodyRef, onTemplateDrop, owner, refreshDropZone, setTemplateDrag]);

  const enabled = !!onTemplateDrop;
  reactHostPort.useEffect(() => enabled ? () => endWindowTemplateDrag(owner) : undefined, [owner, enabled]);

  const templatePreviewDrag = reactHostPort.useMemo((): ModeDragState | null => {
    if (!templateDrag) return null;
    return {
      dragKind: "tab",
      windowId: MODE_TEMPLATE_PREVIEW_WINDOW_ID,
      stackPath: [],
      tabIndex: -1,
      pointerId: -1,
      ghostLabel: templateDrag.label,
      x: templateDrag.x,
      y: templateDrag.y,
    };
  }, [templateDrag]);

  const previewDragState = dragState ?? templatePreviewDrag;

  const draggedPreviewTitle = previewDragState ? (windowsById.get(previewDragState.windowId)?.title ?? previewDragState.ghostLabel) : "";
  const draggedPreviewIconId = previewDragState ? windowsById.get(previewDragState.windowId)?.iconId : undefined;
  const tabInsertPreview = resolveModeTabInsertPreview(previewDragState, dropZone);
  const draggedInsertTabs = reactHostPort.useMemo<ModeDockContextValue["draggedInsertTabs"]>(() => {
    if (templateDrag) return [{ id: MODE_TEMPLATE_PREVIEW_WINDOW_ID, title: templateDrag.label, iconId: "app-window" }];
    if (!dragState) return [];
    return modeDockDragInsertTabs(
      layoutState,
      dragState,
      (windowId) => windowsById.get(windowId)?.title ?? windowId,
      (windowId) => windowsById.get(windowId)?.iconId ?? "app-window",
    );
  }, [dragState, layoutState, templateDrag, windowsById]);

  const noopDrag = reactHostPort.useCallback(() => {}, []);
  const canMaximize = collectWindowIds(layoutState).length > 1;
  return { canMaximize, previewDragState, tabInsertPreview, draggedInsertTabs, noopDrag, handleExternalTemplateDragOver, handleExternalTemplateDrop, draggedPreviewTitle, draggedPreviewIconId };
}

/** ⌨ Builds the new window callback, the keybindings, the dock and render contexts and the rendered body. */
export function useModeShortcutsAndContexts({ keepLastWindow, canMaximize, maximizedStackPath, setMaximizedStackPath, onWindowOpenInNewWindow, activeWindowId, closeWindow, layoutState, toggleMaximize, previewDragState, tabInsertPreview, draggedInsertTabs, registerStackDropTargets, mobile, noopDrag, startTabDrag, clearPendingDrag, activateWindow, deactivateActiveWindow, windowsById, onAxisLayoutChanged, onJoinCornerResize, registerAxisGroup, registerAxisElement, dragState, modeT, children }: Pick<ReturnType<typeof useModeTemplateDropAndPreview>, "canMaximize" | "previewDragState" | "tabInsertPreview" | "draggedInsertTabs" | "noopDrag"> & Pick<ReturnType<typeof useModeLayoutState>, "maximizedStackPath" | "setMaximizedStackPath" | "layoutState" | "windowsById" | "dragState" | "modeT"> & { readonly onWindowOpenInNewWindow: ((windowId: string) => void) | undefined; readonly activeWindowId: string | null; readonly mobile: boolean; readonly children: React.ReactNode } & Pick<ReturnType<typeof useModeWindowCallbacks>, "closeWindow" | "toggleMaximize" | "registerStackDropTargets" | "startTabDrag" | "clearPendingDrag" | "activateWindow" | "deactivateActiveWindow"> & Pick<ReturnType<typeof useModeDragEffectsAndAxisCallbacks>, "onAxisLayoutChanged" | "onJoinCornerResize" | "registerAxisGroup" | "registerAxisElement"> & Readonly<{ keepLastWindow: boolean }>) {
  reactHostPort.useEffect(() => {
    if (canMaximize || maximizedStackPath === null) return;
    setMaximizedStackPath(null);
  }, [canMaximize, maximizedStackPath]);

  const openWindowInNewWindow = reactHostPort.useCallback(
    (windowId: string) => {
      onWindowOpenInNewWindow?.(windowId);
    },
    [onWindowOpenInNewWindow],
  );

  useControlKeybinding(
    "ui.window.close",
    () => {
      if (!activeWindowId || keepLastWindow && !canMaximize) return;
      closeWindow(activeWindowId);
    },
    { enabled: Boolean(activeWindowId) },
    [activeWindowId, canMaximize, closeWindow, keepLastWindow],
  );

  useControlKeybinding(
    "ui.window.focus",
    () => {
      if (!activeWindowId) return;
      const stackPath = modeStackPathOf(layoutState, activeWindowId);
      if (stackPath === null) return;
      toggleMaximize(stackPath);
    },
    { enabled: Boolean(activeWindowId) && canMaximize },
    [activeWindowId, canMaximize, layoutState, toggleMaximize],
  );

  useControlKeybinding(
    "ui.window.newWindow",
    () => {
      if (!activeWindowId) return;
      openWindowInNewWindow(activeWindowId);
    },
    { enabled: Boolean(activeWindowId) && Boolean(onWindowOpenInNewWindow) },
    [activeWindowId, onWindowOpenInNewWindow, openWindowInNewWindow],
  );

  const dockContext = reactHostPort.useMemo<ModeDockContextValue>(
    () => ({
      dragState: previewDragState,
      tabInsertPreview,
      draggedInsertTabs,
      registerStackDropTargets,
      startTabDrag: mobile ? noopDrag : startTabDrag,
      clearPendingDrag,
      closeWindow,
      closable: !keepLastWindow || canMaximize,
      activateWindow,
      deactivateActiveWindow,
      maximizedStackPath,
      canMaximize,
      toggleMaximize,
    }),
    [mobile, noopDrag, previewDragState, tabInsertPreview, draggedInsertTabs, registerStackDropTargets, startTabDrag, clearPendingDrag, closeWindow, keepLastWindow, activateWindow, deactivateActiveWindow, maximizedStackPath, canMaximize, toggleMaximize],
  );

  const renderContext = reactHostPort.useMemo<ModeRenderContext>(
    () => ({ windowsById, activeWindowId, onAxisLayoutChanged, onJoinCornerResize, registerAxisGroup, registerAxisElement }),
    [windowsById, activeWindowId, onAxisLayoutChanged, onJoinCornerResize, registerAxisGroup, registerAxisElement],
  );

  const dockOutLayout = reactHostPort.useMemo(() => (dragState ? modeDockOutLayout(layoutState, dragState) : layoutState), [layoutState, dragState]);

  const maximizedStack = maximizedStackPath !== null ? readModeStack(dockOutLayout, maximizedStackPath) : null;

  const orderedWindows = collectModeWindows(dockOutLayout);
  const orderedWindowIds = orderedWindows.map(windowIdOf);
  const hasWindows = orderedWindowIds.length > 0;
  const emptyShellNotice = resolveTranslationLabel(modeT("ui.display.emptyShell"));

  /** 📱️ Mobile has no split-pane window manager: every window collapses into one tab stack, rendered through the same {@link ModeDockStack} chrome (tab bar, utility bar, measures, engagement) as desktop. */
  const mobileFlatStack: WindowLayoutStackNode | null = mobile
    ? {
        kind: "stack",
        children: orderedWindows,
        activeWindowId: (activeWindowId && orderedWindowIds.includes(activeWindowId) ? activeWindowId : orderedWindowIds[0]) ?? undefined,
      }
    : null;

  const body =
    children ??
    (mobile ? (
      mobileFlatStack && mobileFlatStack.children.length > 0 ? (
        <ModeDockContext.Provider value={dockContext}>
          <ModeDockStack stackPath={[]} node={mobileFlatStack} windowsById={windowsById} activeWindowId={activeWindowId} mobile />
        </ModeDockContext.Provider>
      ) : null
    ) : maximizedStack ? (
      <ModeDockContext.Provider value={dockContext}>
        <ModeDockStack stackPath={maximizedStackPath!} node={maximizedStack} windowsById={windowsById} activeWindowId={activeWindowId} />
      </ModeDockContext.Provider>
    ) : (
      <ModeDockContext.Provider value={dockContext}>{renderModeDockNode(dockOutLayout as WindowLayoutPanel, [], renderContext)}</ModeDockContext.Provider>
    ));
  return { hasWindows, emptyShellNotice, body };
}
