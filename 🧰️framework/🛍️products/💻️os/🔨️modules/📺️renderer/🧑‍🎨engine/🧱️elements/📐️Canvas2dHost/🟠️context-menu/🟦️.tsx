/** 🟠️ The context menu phase of Canvas2dHost. */
import { useCallback, useEffect, type MouseEvent } from "../../⚛️react-port/🟦️.ts";
import { openSurfaceContextMenu } from "../../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import type { useSceneState } from "../🔶️scene/🟦️.tsx";
import { attachTouchContextMenuV1 } from "../../👆️long-press/🟦️.ts";
import { WORLD3D_SUGGESTIONS_LONG_PRESS_V1 } from "../../🌐️World3dHost/🔗️instance-selection/🟦️.ts";
import { canvasViewMenuRowsV1 } from "../🧭️navigation/🟦️.ts";
import type { JsonLayersCanvasSession } from "../🗂️layers-session/🟦️.ts";

/** 🟡 Builds onContextMenu of Canvas2dHost. */
export function useContextMenu({ sessionRef, requestContextMenu, node, windowInstanceId, mapContextMenu, shellContextMenuFallback, setContextMenu, containerRef, setViewportSize }: { readonly sessionRef: { readonly current: Pick<JsonLayersCanvasSession, "consumeRightDragged" | "contextTarget" | "fit"> | null }; readonly requestContextMenu: ((request: import("../../../../../../../../../\uD83E\uDDF0\uFE0Fframework/\uD83D\uDD28\uFE0Fmodules/\uD83D\uDEC2\uFE0Fmanifest/\uD83D\uDCCB\uFE0Fcontext-menu/\uD83D\uDFE6\uFE0F").UiContextMenuRequest) => Promise<readonly import("../../../../../../../../../\uD83E\uDDF0\uFE0Fframework/\uD83D\uDCE6\uFE0Fpackages/\uD83D\uDFE6\uFE0Ftypescript/\uD83D\uDFE6\uFE0F").ContextMenuItemSpec[]>) | undefined; readonly node: import("../../../../../../../../../\uD83E\uDDF0\uFE0Fframework/\uD83D\uDCE6\uFE0Fpackages/\uD83D\uDFE6\uFE0Ftypescript/\uD83D\uDFE6\uFE0F").UiComponentSceneNode } & Pick<ReturnType<typeof useSceneState>, "windowInstanceId" | "mapContextMenu" | "shellContextMenuFallback" | "setContextMenu" | "containerRef" | "setViewportSize">) {
  //#region ContextMenu
  /** 🖱️ Asks the app for its rows with the hit layer and the shown selection, then adds the canvas view rows. */
  const onContextMenu = useCallback(
    (event: MouseEvent<HTMLDivElement>): void => {
      if (sessionRef.current?.consumeRightDragged()) {
        event.preventDefault();
        event.stopPropagation();
        return;
      }
      if (!requestContextMenu) return;
      event.preventDefault();
      event.stopPropagation();
      const rect = event.currentTarget.getBoundingClientRect();
      const target = sessionRef.current?.contextTarget(event.clientX - rect.left, event.clientY - rect.top) ?? { hits: [], selection: [] };
      void (async () => {
        const menu = await openSurfaceContextMenu(
          requestContextMenu,
          {
            menu: { id: "canvas2d", args: null },
            surface: { surfaceId: node.surfaceId, kind: "canvas2d", hits: [...target.hits], selection: target.selection.map((group) => ({ domain: group.domain, ids: [...group.ids] })) },
            windowInstanceId: windowInstanceId ?? undefined,
            point: { x: event.clientX, y: event.clientY },
          },
          mapContextMenu,
          shellContextMenuFallback,
        );
        const view = canvasViewMenuRowsV1(document.documentElement.lang, (scope) => void sessionRef.current?.fit(scope), target.selection.length > 0);
        setContextMenu({ x: event.clientX, y: event.clientY, ...menu, items: [...menu.items, ...view] });
      })();
    },
    [mapContextMenu, node.surfaceId, requestContextMenu, shellContextMenuFallback, windowInstanceId],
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
  return { onContextMenu };
}
