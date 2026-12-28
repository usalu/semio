import { editorMenuKey } from "../../⌨️editor-input/menu.ts";
/** 🖱️ The app context menu of interpreted tree rows, opened by pointer or by Shift+F10 / the menu key. */
import { ContextMenuController, useLabel } from "@semio-tech/ui-react";
import { type UiNodeRecord } from "@semio-tech/framework";
import { useLayoutEffect, useRef, useState, type KeyboardEvent, type MouseEvent, type ReactElement } from "../../⚛️react-port/🟦️.ts";
import { contextPickV1, useWindowSurfaceMenuV1, useSurfaceMenuMapper, type SurfaceContextMenuResult } from "../🖱️surface-menu/🟦️.ts";
import { type UiInterpreterContext } from "../🧷️interpreter-context/🟦️.ts";

/** 🪪️ The record key of the tree row around `target`, or `null` when `target` is not inside a known row. */
export function treeMenuRow(target: Element | null, rows: ReadonlyMap<string, UiNodeRecord> | undefined): { readonly element: Element; readonly record: UiNodeRecord } | null {
  for (let element = target?.closest('[role="treeitem"]') ?? null; element; element = element.parentElement?.closest('[role="treeitem"]') ?? null) {
    const record = rows?.get(element.id);
    if (record?.key) return { element, record };
  }
  return null;
}

/** 🎯️ The controller a row's menu commands address: the row's own, else the first one the panel's document declares. */
export function treeMenuController(row: UiNodeRecord, nodes: Iterable<UiNodeRecord>): string | undefined {
  for (const record of [row, ...nodes]) {
    const scope = (record.component.type === "treeItem" ? record.component.target?.scope : undefined) ?? record.bindings?.[0]?.action.scope;
    if (scope) return scope;
  }
  return undefined;
}

function rowMenuPoint(element: Element) {
  const rect = element.getBoundingClientRect();
  return { x: rect.left + Math.min(24, rect.width / 2), y: rect.bottom };
}

export function useTreeRowContextMenu(context: UiInterpreterContext, rows: () => ReadonlyMap<string, UiNodeRecord> | undefined, domainId: string | null, selected: readonly string[]): { readonly onContextMenu: (event: MouseEvent) => void; readonly onKeyDown: (event: KeyboardEvent) => void; readonly menu: ReactElement | null } {
  const [open, setOpen] = useState<(SurfaceContextMenuResult & { readonly x: number; readonly y: number }) | null>(null);
  const title = useLabel(open?.titleKey ?? "ui.surfaceContextMenu.workspace");
  const surfaceId = context.store.getState().surface;
  const startMenu = useWindowSurfaceMenuV1(context.store, surfaceId, !!context.requestContextMenu, setOpen);
  const mapSpecs = useSurfaceMenuMapper();
  const liveRows = useRef(rows);
  useLayoutEffect(() => { liveRows.current = rows; }, [rows]);
  const openMenuForRow = (event: MouseEvent | KeyboardEvent): void => {
    const request = context.requestContextMenu;
    if (event.defaultPrevented || !request) return;
    const row = treeMenuRow(event.target as Element, rows());
    if (!row) return;
    const controllerId = treeMenuController(row.record, context.store.getState().nodes.values());
    if (!controllerId) return;
    event.preventDefault();
    event.stopPropagation();
    const keyboard = "key" in event;
    const point = keyboard ? rowMenuPoint(row.element) : { x: event.clientX, y: event.clientY };
    const ownsRow = () => {
      if (!row.element.isConnected) return false;
      const live = liveRows.current()?.get(row.element.id);
      const state = context.store.getState();
      return state.surface === surfaceId && live?.key === row.record.key && !!live && treeMenuController(live, state.nodes.values()) === controllerId;
    };
    const granularity = row.record.component.type === "treeItem" ? row.record.component.granularity : undefined;
    const pick = contextPickV1(domainId && granularity ? { domainId, granularity } : null, row.record.key, selected);
    void startMenu(row.element, async openMenu => {
      if (pick) await context.onAction({ controllerId, action: pick.action, args: { ...pick.args } });
      if (!ownsRow()) return;
      const menu = await openMenu(request, {
        menu: { id: "tree", args: null },
        surface: { surfaceId, kind: "tree", hits: [{ domain: "row", id: row.record.key }], selection: [] },
        point,
      }, specs => mapSpecs(specs, (action, args) => {
        if (ownsRow()) void context.onAction({ controllerId, action, args });
      }), undefined);
      if (menu?.items.length && ownsRow()) setOpen({ ...point, ...menu });
    }, keyboard && event.target instanceof HTMLElement ? event.target : undefined);
  };
  const onKeyDown = (event: KeyboardEvent): void => {
    if (editorMenuKey(event)) openMenuForRow(event);
  };
  const menu = open ? <ContextMenuController title={title} open position={open} items={open.items} onOpenChange={(next) => { if (!next) setOpen(null); }} /> : null;
  return { onContextMenu: openMenuForRow, onKeyDown, menu };
}
