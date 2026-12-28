import { useCallback, useContext, useState, type MouseEvent } from "../../⚛️react-port/🟦️.ts";
import type { ComponentSceneHostProps, PluginContextMenuRequest } from "@semio-tech/framework";
import { useLabel } from "@semio-tech/ui-react";
import { WindowInstanceIdContext } from "../🌉️scene-host-contract/🟦️.ts";
import { surfaceActionArgs } from "../🌉️scene-host-contract/surface-action.ts";
import { useMapContextMenuSpecs, useShellContextMenuFallback, useWindowSurfaceMenuV1, type SurfaceContextMenuResult } from "./🟦️.ts";

type ReviewSurface = "graphTimeline" | "eventFeed" | "diffView";

/** 🖱️ Builds the review surface menu request, including an event entry when one was targeted. */
export function reviewMenuRequestV1(kind: ReviewSurface, surfaceId: string, point: { readonly x: number; readonly y: number }, entryId?: string): PluginContextMenuRequest {
  return { menu: { id: kind, args: null }, surface: { surfaceId, kind, hits: kind === "eventFeed" && entryId !== undefined ? [{ domain: "entry", id: entryId }] : [], selection: [] }, point };
}

/** 🪟️ Opens review menus under the mounted surface and window ownership. */
export function useReviewMenu(kind: ReviewSurface, { node, onAction, requestContextMenu }: ComponentSceneHostProps) {
  const windowId = useContext(WindowInstanceIdContext);
  const [menu, setMenu] = useState<(SurfaceContextMenuResult & { readonly x: number; readonly y: number }) | null>(null);
  const title = useLabel(menu?.titleKey ?? (kind === "eventFeed" ? "ui.surfaceContextMenu.event" : kind === "diffView" ? "ui.surfaceContextMenu.diff" : "ui.surfaceContextMenu.history"));
  const dispatch = useCallback((action: string, args?: Record<string, unknown>) => {
    onAction({ controllerId: node.controllerId, action, args: surfaceActionArgs(node.surfaceId, args, windowId ?? undefined) });
  }, [node.controllerId, node.surfaceId, onAction, windowId]);
  const map = useMapContextMenuSpecs(dispatch);
  const fallback = useShellContextMenuFallback();
  const start = useWindowSurfaceMenuV1(node.controllerId, node.surfaceId);
  const open = useCallback((event: MouseEvent<HTMLElement>, entryId?: string) => {
    if (!requestContextMenu) return;
    event.preventDefault();
    event.stopPropagation();
    const point = { x: event.clientX, y: event.clientY };
    void start(event.currentTarget, async openMenu => {
      const result = await openMenu(requestContextMenu, reviewMenuRequestV1(kind, node.surfaceId, point, entryId), map, fallback);
      if (result) setMenu({ ...point, ...result });
    });
  }, [requestContextMenu, start, kind, node.surfaceId, map, fallback]);
  return { open, dispatch, controller: { title, open: menu !== null, position: menu ?? { x: 0, y: 0 }, items: menu?.items ?? [], onOpenChange: (open: boolean) => { if (!open) setMenu(null); } } };
}
