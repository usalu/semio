import { editorMenuKey, editorMenuAnchor } from "../../⌨️editor-input/menu.ts";
import { surfaceActionArgs } from "../🌉️scene-host-contract/surface-action.ts";
import { useCallback, useRef, useState, type KeyboardEvent, type MouseEvent } from "../../⚛️react-port/🟦️.ts";
import type { ComponentSceneHostProps } from "@semio-tech/framework";
import { useLabel } from "@semio-tech/ui-react";
import { contextMenuSurfaceTitleKeys, useWindowSurfaceMenuV1, useSurfaceMenuMapper, type SurfaceContextMenuResult } from "./🟦️.ts";

type ReviewKind = "diffView" | "graphTimeline" | "eventFeed";

/** 🗂️ Only the latest menu from the mounted review surface may present or dispatch. */
export function useReviewMenu(kind: ReviewKind, { node, onAction, requestContextMenu }: ComponentSceneHostProps) {
  const { surfaceId, controllerId } = node;
  const enabled = !!node[kind] && !!requestContextMenu;
  const revision = useRef(0);
  const [menu, setMenu] = useState<(SurfaceContextMenuResult & { x: number; y: number; ticket: number }) | null>(null);
  const startMenu = useWindowSurfaceMenuV1(controllerId, surfaceId, enabled, setMenu);
  const label = useLabel(contextMenuSurfaceTitleKeys[kind]);
  const title = useLabel(menu?.titleKey ?? contextMenuSurfaceTitleKeys[kind]);
  const dispatch = useCallback((action: string, args?: Record<string, unknown>) => {
    onAction({ controllerId, action, args: surfaceActionArgs(surfaceId, args) });
  }, [controllerId, surfaceId, onAction]);
  const mapSpecs = useSurfaceMenuMapper();
  const trigger = (entryId?: string) => {
    if (!enabled || !requestContextMenu) return {};
    const open = (event: KeyboardEvent<HTMLElement> | MouseEvent<HTMLElement>) => {
      if (event.defaultPrevented) return;
      const keyboard = "key" in event;
      if (keyboard && !editorMenuKey(event)) return;
      const anchor = keyboard && event.target instanceof HTMLElement ? event.target : event.currentTarget;
      if (keyboard && anchor !== event.currentTarget && anchor.closest("input,textarea,select,button,[contenteditable=true]")) return;
      event.preventDefault();
      event.stopPropagation();
      const ticket = ++revision.current;
      const point = keyboard ? editorMenuAnchor(anchor) : { x: event.clientX, y: event.clientY };
      void startMenu(anchor, async openMenu => {
        const result = await openMenu(requestContextMenu, {
          menu: { id: kind, args: null },
          surface: { surfaceId, kind, hits: entryId === undefined ? [] : [{ domain: "entry", id: entryId }], selection: [] },
          point,
        }, specs => mapSpecs(specs, (action, args) => {
          if (ticket === revision.current) dispatch(action, args);
        }), undefined);
        if (result && ticket === revision.current && (!keyboard || anchor.ownerDocument.activeElement === anchor)) setMenu({ ticket, ...point, ...result });
      }, keyboard ? anchor : undefined);
    };
    return { tabIndex: 0, "aria-haspopup": "menu" as const, "aria-keyshortcuts": "ContextMenu Shift+F10", onContextMenu: open, onKeyDown: open };
  };
  const controller = {
    title,
    open: !!menu,
    position: menu ?? { x: 0, y: 0 },
    items: menu?.items ?? [],
    onOpenChange(visible: boolean) {
      if (!visible && revision.current === menu?.ticket) {
        revision.current++;
        setMenu(null);
      }
    },
  };
  return { trigger, controller, dispatch, label };
}
