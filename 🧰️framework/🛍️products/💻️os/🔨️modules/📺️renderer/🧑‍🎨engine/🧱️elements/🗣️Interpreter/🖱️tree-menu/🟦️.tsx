/** 🖱️ The app context menu of interpreted tree rows, opened by pointer or by Shift+F10 / the menu key. */
import { ContextMenuController, useLabel } from "@semio-tech/ui-react";
import { type UiNodeRecord } from "@semio-tech/framework";
import { useContext, useRef, useState, type KeyboardEvent, type MouseEvent, type ReactElement } from "../../⚛️react-port/🟦️.ts";
import { contextPickV1, openSurfaceContextMenu, useMapContextMenuSpecs, type SurfaceContextMenuResult } from "../🖱️surface-menu/🟦️.ts";
import { WindowInstanceIdContext } from "../🌉️scene-host-contract/🟦️.ts";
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

export function useTreeRowContextMenu(context: UiInterpreterContext, rows: () => ReadonlyMap<string, UiNodeRecord> | undefined, domainId: string | null, selected: readonly string[]): { readonly onContextMenu: (event: MouseEvent) => void; readonly onKeyDown: (event: KeyboardEvent) => void; readonly menu: ReactElement | null } {
  const windowInstanceId = useContext(WindowInstanceIdContext);
  const [open, setOpen] = useState<(SurfaceContextMenuResult & { readonly x: number; readonly y: number }) | null>(null);
  const title = useLabel(open?.titleKey ?? "ui.surfaceContextMenu.workspace");
  const controllerRef = useRef("");
  const latestRef = useRef(0);
  const mapSpecs = useMapContextMenuSpecs((action, args) => void context.onAction({ controllerId: controllerRef.current, action, args }));
  const onContextMenu = (event: MouseEvent): void => {
    const request = context.requestContextMenu;
    if (event.defaultPrevented || !request) return;
    const row = treeMenuRow(event.target as Element, rows());
    if (!row) return;
    const surfaceId = context.store.getState().surface;
    const controllerId = treeMenuController(row.record, context.store.getState().nodes.values());
    if (!controllerId) return;
    event.preventDefault();
    event.stopPropagation();
    const point = { x: event.clientX, y: event.clientY };
    const sequence = ++latestRef.current;
    const granularity = row.record.component.type === "treeItem" ? row.record.component.granularity : undefined;
    const pick = contextPickV1(domainId && granularity ? { domainId, granularity } : null, row.record.key, selected);
    void Promise.resolve(pick ? context.onAction({ controllerId, action: pick.action, args: { ...pick.args } }) : undefined).then(() => openSurfaceContextMenu(request, { menu: { id: "tree", args: null }, surface: { surfaceId, kind: "tree", hits: [{ domain: "row", id: row.record.key }], selection: [] }, windowInstanceId: windowInstanceId || undefined, point }, mapSpecs, undefined)).then((menu) => {
      if (sequence !== latestRef.current || menu.items.length === 0) return;
      controllerRef.current = controllerId;
      setOpen({ ...point, ...menu });
    });
  };
  const onKeyDown = (event: KeyboardEvent): void => {
    if (event.defaultPrevented || !(event.key === "ContextMenu" || (event.shiftKey && event.key === "F10"))) return;
    const element = (event.target as Element).closest('[role="treeitem"]');
    if (!element) return;
    event.preventDefault();
    const rect = element.getBoundingClientRect();
    element.dispatchEvent(new window.MouseEvent("contextmenu", { bubbles: true, cancelable: true, clientX: rect.left + Math.min(24, rect.width / 2), clientY: rect.bottom }));
  };
  const menu = open ? <ContextMenuController title={title} open position={open} items={open.items} onOpenChange={(next) => { if (!next) setOpen(null); }} /> : null;
  return { onContextMenu, onKeyDown, menu };
}
