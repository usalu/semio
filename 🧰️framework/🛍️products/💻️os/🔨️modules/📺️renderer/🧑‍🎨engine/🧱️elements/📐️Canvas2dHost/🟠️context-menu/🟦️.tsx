/** 🟠️ The context menu phase of Canvas2dHost. */
import { useCallback, useEffect, type KeyboardEvent, type MouseEvent } from "../../⚛️react-port/🟦️.ts";
import { contextPickV1, openSurfaceContextMenu } from "../../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import type { useSceneState } from "../🔶️scene/🟦️.tsx";
import { attachTouchContextMenuV1 } from "../../👆️long-press/🟦️.ts";
import { WORLD3D_SUGGESTIONS_LONG_PRESS_V1 } from "../../🌐️World3dHost/🔗️instance-selection/🟦️.ts";
import { canvasViewMenuRowsV1 } from "../🧭️navigation/🟦️.ts";
import type { JsonLayersCanvasSession } from "../🗂️layers-session/🟦️.ts";

/** 🟡 Builds onContextMenu of Canvas2dHost. */
export function useContextMenu({ sessionRef, requestContextMenu, node, windowInstanceId, mapContextMenu, shellContextMenuFallback, setContextMenu, containerRef, setViewportSize, dispatch }: { readonly sessionRef: { readonly current: Pick<JsonLayersCanvasSession, "consumeRightDragged" | "contextPick" | "contextTarget" | "fit" | "gestureTakesSecondary"> | null }; readonly requestContextMenu: ((request: import("../../../../../../../../../\uD83E\uDDF0\uFE0Fframework/\uD83D\uDD28\uFE0Fmodules/\uD83D\uDEC2\uFE0Fmanifest/\uD83D\uDCCB\uFE0Fcontext-menu/\uD83D\uDFE6\uFE0F").UiContextMenuRequest) => Promise<readonly import("../../../../../../../../../\uD83E\uDDF0\uFE0Fframework/\uD83D\uDCE6\uFE0Fpackages/\uD83D\uDFE6\uFE0Ftypescript/\uD83D\uDFE6\uFE0F").ContextMenuItemSpec[]>) | undefined; readonly node: import("../../../../../../../../../\uD83E\uDDF0\uFE0Fframework/\uD83D\uDCE6\uFE0Fpackages/\uD83D\uDFE6\uFE0Ftypescript/\uD83D\uDFE6\uFE0F").UiComponentSceneNode } & Pick<ReturnType<typeof useSceneState>, "windowInstanceId" | "mapContextMenu" | "shellContextMenuFallback" | "setContextMenu" | "containerRef" | "setViewportSize" | "dispatch">) {
  //#region ContextMenu
  const openAt = useCallback(
    (point: { readonly x: number; readonly y: number }, target: ReturnType<JsonLayersCanvasSession["contextTarget"]>, pointed?: { readonly x: number; readonly y: number }): void => {
      if (!requestContextMenu) return;
      void (async () => {
        const selected = target.selection.flatMap((group) => group.ids);
        const pick = contextPickV1(target.pick, target.hits[0]?.id, selected);
        if (pick) await dispatch(pick.action, { ...pick.args });
        if (pointed) await sessionRef.current?.contextPick(pointed.x, pointed.y);
        const selection = pick ? [{ domain: "object", ids: [target.hits[0]!.id] }] : target.selection;
        const menu = await openSurfaceContextMenu(
          requestContextMenu,
          {
            menu: { id: "canvas2d", args: null },
            surface: { surfaceId: node.surfaceId, kind: "canvas2d", hits: [...target.hits], selection: selection.map((group) => ({ domain: group.domain, ids: [...group.ids] })) },
            windowInstanceId: windowInstanceId ?? undefined,
            point,
          },
          mapContextMenu,
          shellContextMenuFallback,
        );
        const view = canvasViewMenuRowsV1(document.documentElement.lang, (scope) => void sessionRef.current?.fit(scope), selection.length > 0);
        setContextMenu({ ...point, ...menu, items: [...menu.items, ...view] });
      })();
    },
    [dispatch, mapContextMenu, node.surfaceId, requestContextMenu, shellContextMenuFallback, windowInstanceId],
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
      if (event.defaultPrevented || !requestContextMenu || !(event.key === "ContextMenu" || (event.shiftKey && event.key === "F10"))) return;
      event.preventDefault();
      event.stopPropagation();
      const rect = event.currentTarget.getBoundingClientRect();
      openAt({ x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 }, sessionRef.current?.contextTarget(Number.NEGATIVE_INFINITY, Number.NEGATIVE_INFINITY) ?? { hits: [], selection: [] });
    },
    [openAt, requestContextMenu],
  );
  //#endregion ContextMenu

  useEffect(() => containerRef.current ? attachTouchContextMenuV1(containerRef.current, WORLD3D_SUGGESTIONS_LONG_PRESS_V1) : undefined, []);

  useEffect(() => {
    const element = containerRef.current;
    if (!element) return;
    const observer = new ResizeObserver((entries) => {
      const entry = entries[0];
      if (!entry) return;
      setViewportSize({ width: entry.contentRect.width, height: entry.contentRect.height });
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, []);
  return { onContextMenu, onContextMenuKey };
}
