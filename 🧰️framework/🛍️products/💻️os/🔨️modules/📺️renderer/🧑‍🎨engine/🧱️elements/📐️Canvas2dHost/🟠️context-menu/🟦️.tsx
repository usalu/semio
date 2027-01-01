import { editorMenuKey, editorMenuAnchor } from "../../⌨️editor-input/menu.ts";
/** 🟠️ The context menu phase of Canvas2dHost. */
import { useCallback, useEffect, type KeyboardEvent, type MouseEvent } from "../../⚛️react-port/🟦️.ts";
import { useTranslation, useUiKeybindingsByControlId } from "@semio-tech/ui-react";
import { contextPickV1, useAppKeybindingsByActionId, useWindowSurfaceMenuV1 } from "../../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import type { useSceneState } from "../🔶️scene/🟦️.tsx";
import { attachTouchContextMenuV1 } from "../../👆️long-press/🟦️.ts";
import { WORLD3D_SUGGESTIONS_LONG_PRESS_V1 } from "../../🌐️World3dHost/🔗️instance-selection/🟦️.ts";
import { canvasFitShortcutPolicyV1, canvasViewMenuRowsV1 } from "../🧭️navigation/🟦️.ts";
import type { JsonLayersCanvasSession } from "../🗂️layers-session/🟦️.ts";
import { canvasContextClearV1 } from "../🎯️local-select/🟦️.ts";

/** 🟡 Builds onContextMenu of Canvas2dHost. */
export function useContextMenu({ sessionRef, requestContextMenu, node, mapContextMenu, shellContextMenuFallback, setContextMenu, containerRef, dispatch }: { readonly sessionRef: { readonly current: Pick<JsonLayersCanvasSession, "consumeRightDragged" | "contextPick" | "contextTarget" | "fit" | "canFitSelection" | "gestureTakesSecondary"> | null }; readonly requestContextMenu: ((request: import("../../../../../../../../../\uD83E\uDDF0\uFE0Fframework/\uD83D\uDD28\uFE0Fmodules/\uD83D\uDEC2\uFE0Fmanifest/\uD83D\uDCCB\uFE0Fcontext-menu/\uD83D\uDFE6\uFE0F").UiContextMenuRequest) => Promise<readonly import("../../../../../../../../../\uD83E\uDDF0\uFE0Fframework/\uD83D\uDCE6\uFE0Fpackages/\uD83D\uDFE6\uFE0Ftypescript/\uD83D\uDFE6\uFE0F").ContextMenuItemSpec[]>) | undefined; readonly node: import("../../../../../../../../../\uD83E\uDDF0\uFE0Fframework/\uD83D\uDCE6\uFE0Fpackages/\uD83D\uDFE6\uFE0Ftypescript/\uD83D\uDFE6\uFE0F").UiComponentSceneNode } & Pick<ReturnType<typeof useSceneState>, "mapContextMenu" | "shellContextMenuFallback" | "setContextMenu" | "containerRef" | "dispatch">) {
  //#region ContextMenu
  const { i18n } = useTranslation();
  const declaredKeys = useAppKeybindingsByActionId();
  const effectiveKeys = useUiKeybindingsByControlId();
  const startMenu = useWindowSurfaceMenuV1(node.controllerId, node.surfaceId, !!requestContextMenu, setContextMenu);
  const openAt = useCallback(
    (point: { readonly x: number; readonly y: number }, target: ReturnType<JsonLayersCanvasSession["contextTarget"]>, pointed?: { readonly x: number; readonly y: number }, focusTarget?: HTMLElement): void => {
      if (!requestContextMenu) return;
      void startMenu(containerRef.current, async (openMenu, current, bind) => {
        const selected = target.selection.flatMap((group) => group.ids);
        const requestFor = (selection: ReturnType<JsonLayersCanvasSession["contextTarget"]>["selection"]) => ({
          menu: { id: "canvas2d", args: null },
          surface: { surfaceId: node.surfaceId, kind: "canvas2d" as const, hits: [...target.hits], selection: selection.map((group) => ({ domain: group.domain, ids: [...group.ids] })) },
          point,
        });
        const clear = await canvasContextClearV1(target, pointed !== undefined, async () => {
          const menu = await openMenu(requestContextMenu, requestFor(target.selection), mapContextMenu, undefined);
          return menu !== null && menu.items.length > 0;
        });
        if (!current()) return;
        const pick = clear ?? contextPickV1(target.pick, target.hits[0]?.id, selected);
        if (pick) await dispatch(pick.action, { ...pick.args });
        if (!current()) return;
        if (pointed) await sessionRef.current?.contextPick(pointed.x, pointed.y);
        const selection = clear ? [] : pick ? [{ domain: pick.args.domainId, ids: [target.hits[0]!.id] }] : target.selection;
        const menu = await openMenu(
          requestContextMenu,
          requestFor(selection),
          mapContextMenu,
          shellContextMenuFallback,
        );
        if (!menu) return;
        const canFitSelection = !clear && (pick ? selection.length > 0 : sessionRef.current?.canFitSelection() ?? selection.length > 0);
        const policy = canvasFitShortcutPolicyV1(declaredKeys, effectiveKeys);
        const view = canvasViewMenuRowsV1(i18n.language ?? "", (scope) => {
          if (policy[scope].managed) void dispatch(scope === "all" ? "fitDrawing" : "fitSelection");
          else void sessionRef.current?.fit(scope);
        }, canFitSelection, policy);
        setContextMenu({ ...point, ...menu, items: [...menu.items, ...bind(view)] });
      }, focusTarget);
    },
    [i18n, startMenu, dispatch, mapContextMenu, node.surfaceId, requestContextMenu, shellContextMenuFallback, containerRef, sessionRef, declaredKeys, effectiveKeys],
  );
  /** 🖱️ Asks the app for its rows with the hit layer and the shown selection, then adds the canvas view rows. */
  const onContextMenu = useCallback(
    (event: MouseEvent<HTMLDivElement>): void => {
      if (sessionRef.current?.consumeRightDragged() || sessionRef.current?.gestureTakesSecondary()) {
        event.preventDefault();
        event.stopPropagation();
        return;
      }
      if (!requestContextMenu) return;
      event.preventDefault();
      event.stopPropagation();
      const rect = event.currentTarget.getBoundingClientRect();
      const at = { x: event.clientX - rect.left, y: event.clientY - rect.top };
      const pointer = event.button === 2 || event.ctrlKey;
      openAt({ x: event.clientX, y: event.clientY }, sessionRef.current?.contextTarget(pointer ? at.x : Number.NEGATIVE_INFINITY, pointer ? at.y : Number.NEGATIVE_INFINITY) ?? { hits: [], selection: [] }, pointer ? at : undefined);
    },
    [openAt, requestContextMenu],
  );
  /** ⌨️ Shift+F10 and the menu key open the selection's menu at the canvas centre; no layer counts as pointed at. */
  const onContextMenuKey = useCallback(
    (event: KeyboardEvent<HTMLDivElement>): void => {
      if (!requestContextMenu || !editorMenuKey(event)) return;
      event.preventDefault();
      event.stopPropagation();
      openAt(editorMenuAnchor(event.currentTarget), sessionRef.current?.contextTarget(Number.NEGATIVE_INFINITY, Number.NEGATIVE_INFINITY) ?? { hits: [], selection: [] }, undefined, event.target instanceof HTMLElement ? event.target : event.currentTarget);
    },
    [openAt, requestContextMenu],
  );
  //#endregion ContextMenu

  const mounted = node.canvas2d != null;
  useEffect(() => {
    if (!mounted || !containerRef.current) return;
    return attachTouchContextMenuV1(containerRef.current, WORLD3D_SUGGESTIONS_LONG_PRESS_V1);
  }, [containerRef, mounted]);

  return { onContextMenu, onContextMenuKey };
}
