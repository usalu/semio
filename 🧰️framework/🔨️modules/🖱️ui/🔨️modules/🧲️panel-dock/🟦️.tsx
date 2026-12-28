/** 🧲 Owns the panel dock context, dock targets and the tree-unit drag session shared by panels and tab bars. */
import * as React from "react";
import { reactHostPort } from "../../🧱️elements/🔌️Ports/⚛️react/🟦️.ts";
import { useShellScopeOptional } from "../../🧱️elements/🐚️ShellScope/🟦️.tsx";
import { type Anchor } from "../⚓️panel-anchor/🟦️.ts";

/** 🎯️ Where a dragged tab lands: `"insert"` places it among `parentPath`'s children at `index` (root when `parentPath` is empty); `"child"` appends it as the last child of the branch tab `parentId` (leaf targets never promote to branches in v1). */
export type PanelTabDockTarget = { readonly kind: "insert"; readonly anchor: Anchor; readonly parentPath: readonly string[]; readonly index: number } | { readonly kind: "child"; readonly anchor: Anchor; readonly parentId: string };

/** 🏹️ Where a dragged tree unit lands: `tabId`'s (a leaf's) unit list, at `index`. */
export interface PanelTreeUnitDockTarget {
  readonly anchor: Anchor;
  readonly tabId: string;
  readonly index: number;
}

/** 🚚️ A completed tree-unit drag from leaf `fromTabId` to `target`. */
export interface PanelTreeUnitDockMove {
  readonly unitId: string;
  readonly fromTabId: string;
  readonly target: PanelTreeUnitDockTarget;
}

/** 🌱️ `dataTransfer` MIME identifying a tree-unit drag between leaf tabs. */
export const PANEL_TREE_UNIT_MIME = "application/x-semio-panel-tree-unit";

/** ↕️ `dataTransfer` MIME identifying a tree-section reorder drag within one {@link Tree}. */
export const TREE_SECTION_REORDER_MIME = "application/x-semio-tree-section-reorder";

export interface PanelTreeUnitDragSession {
  readonly tabId: string;
  readonly unitId: string;
  readonly label: string;
}

interface DockDrag {
  session: PanelTreeUnitDragSession | null;
  finish?: () => void;
  listeners: Set<() => void>;
}

const dockDrags = new WeakMap<object, DockDrag>();

function dragFor(owner: object): DockDrag {
  let drag = dockDrags.get(owner);
  if (!drag) {
    drag = { session: null, listeners: new Set() };
    dockDrags.set(owner, drag);
  }
  return drag;
}

/** 🪟️ All docks of one shell share a drag owner. Standalone docks are independent. */
export function usePanelDragOwner() {
  const scope = useShellScopeOptional();
  const dock = usePanelDockContext();
  return scope?.rootRef ?? dock;
}

/** 🧲️ Start one unit transfer and return a cancellation bound to that transfer. */
export function beginPanelTreeUnitDrag(session: PanelTreeUnitDragSession, owner: object, finish?: () => void): () => void {
  const drag = dragFor(owner);
  drag.finish?.();
  drag.session = session;
  drag.finish = finish;
  drag.listeners.forEach(listener => listener());
  return () => {
    if (drag.session === session) endPanelTreeUnitDrag(owner);
  };
}

/** ⏹️ Retire the transfer before publishing its drop or cancellation. */
export function endPanelTreeUnitDrag(owner: object): void {
  const drag = dockDrags.get(owner);
  if (!drag?.session) return;
  const finish = drag.finish;
  drag.session = null;
  drag.finish = undefined;
  finish?.();
  drag.listeners.forEach(listener => listener());
}

/** 📖️ Read only this dock's transfer. */
export function readActivePanelTreeUnitDrag(owner: object): PanelTreeUnitDragSession | null {
  return dockDrags.get(owner)?.session ?? null;
}

/** 🔔️ Subscribe to the enclosing shell's available destinations. */
export function usePanelTreeUnitDragActive(): boolean {
  const owner = usePanelDragOwner();
  return reactHostPort.useSyncExternalStore(
    listener => {
      if (!owner) return () => {};
      const { listeners } = dragFor(owner);
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
    () => !!owner && readActivePanelTreeUnitDrag(owner) !== null,
    () => false,
  );
}

/** 🎛️ Business-free ui↔shell contract shared by every {@link Panel} under one {@link PanelDockProvider}. */
export interface PanelDockContextValue {
  readonly dragTabId: string | null;
  readonly draggedSubtreeIds: ReadonlySet<string> | null;
  readonly dropTarget: PanelTabDockTarget | null;
  readonly startTabDrag: (anchor: Anchor, tabId: string, label: string, event: React.PointerEvent<HTMLElement>) => void;
  readonly registerTabRowDropTarget: (anchor: Anchor, parentPath: readonly string[], element: HTMLElement | null) => void;
  readonly onTreeUnitDockDrop: (move: PanelTreeUnitDockMove) => void;
}

export const PanelDockContext = reactHostPort.createContext<PanelDockContextValue | null>(null);

/** 🔌️ The enclosing {@link PanelDockProvider} contract, or `null` outside one, including Layout's private mobile panel. */
export function usePanelDockContext(): PanelDockContextValue | null {
  return reactHostPort.useContext(PanelDockContext);
}
