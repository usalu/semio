import * as React from "react";
import { reactHostPort } from "../../🔌️Ports/⚛️react/🟦️.ts";
import { useShellScopeOptional, useShellFloatingSurfaceHost } from "../../🐚️ShellScope/🟦️.tsx";
import { createPortal } from "react-dom";
import type { TreeDataItem, TreeDataSection } from "../📋️data/🟦️.ts";
import { dropPlaceAttributes, treeDropBand } from "../../../🔨️modules/🫳️pointer-drag/🟦️.tsx";

/** 🖱️ Pointer-driven external drag when native `draggable` does not start inside scroll panels. */
export interface TreePointerPaletteDragController {
  readEncodedDragPayload: (dragData: Record<string, string>) => string | undefined;
  begin: (encoded: string, types: readonly string[], pointerId: number, owner?: object) => void;
  cancel: () => void;
}

export interface TreeDragAndDropController {
  rowReorderMime?: string;
  getDragData?: (context: { items: TreeDataItem[]; sourceItem: TreeDataItem; section: TreeDataSection }) => Record<string, string> | undefined;
  pointerPaletteDrag?: TreePointerPaletteDragController;
  onDragStart?: (context: { owner?: object; items: TreeDataItem[]; sourceItem: TreeDataItem; section: TreeDataSection }) => void;
  onDragEnd?: (context: { items: TreeDataItem[]; sourceItem: TreeDataItem; section: TreeDataSection; pointerRelease?: PointerEvent }) => void;
  handleDrop?: (context: { target: TreeDataItem | TreeDataSection; targetKind: "item" | "section"; data: Record<string, string>; sourceItems: TreeDataItem[]; section: TreeDataSection; dropPosition?: TreeDropPosition }) => void | Promise<void>;
}

export type TreeDropPosition = "before" | "after" | "inside";

/** 📍️ Resolves whether a tree drop lands before, after, or inside a row. */
export function resolveTreeDropPosition(event: React.DragEvent<HTMLElement>, nests = true): TreeDropPosition {
  const rect = event.currentTarget.getBoundingClientRect();
  const y = event.clientY - rect.top;
  if (!nests) return y < rect.height * 0.5 ? "before" : "after";
  if (y < rect.height * 0.25) return "before";
  if (y > rect.height * 0.75) return "after";
  return "inside";
}

/** 🧲️ The `application/x-semio-*` payload MIME a drag carries besides this tree's own row-reorder MIME (a palette row of another panel), or `undefined`. */
export function treeForeignDropMime(types: readonly string[], rowReorderMime: string): string | undefined {
  if (types.includes(rowReorderMime)) return undefined;
  return types.find((kind) => kind.startsWith("application/x-semio-") && kind !== TREE_SECTION_REORDER_MIME_KIND && kind !== CATALOGUE_DRAG_MIME);
}

const TREE_SECTION_REORDER_MIME_KIND = "application/x-semio-tree-section-reorder";

/** 🪆️ Drag data a row carries, with an empty value, when a reordered row may also drop onto it to become its child. */
export const TREE_ROW_NEST_MIME = "application/x-semio-tree-row-nest";

/** 🫳️ Whether a row takes a reordered row at `position`: beside it when it takes reorders at all, inside it only when it takes children. */
export function treeRowAcceptsDrop(dragData: Readonly<Record<string, string>> | undefined, rowReorderMime: string, position: "before" | "after" | "inside" | undefined): boolean {
  if (!dragData?.[rowReorderMime] || position === undefined) return false;
  return position !== "inside" || dragData[TREE_ROW_NEST_MIME] !== undefined;
}

/** ↕️ Whether the middle of a row means "into it": a reorderable row that takes no children splits into before and after instead, so no drop on it is lost. */
export function treeRowNests(dragData: Readonly<Record<string, string>> | undefined, rowReorderMime: string | undefined): boolean {
  return !rowReorderMime || !dragData?.[rowReorderMime] || dragData[TREE_ROW_NEST_MIME] !== undefined;
}

/** 🔀️ True when a drag carries only internal tree reorder data (not palette payloads). */
export function isTreeReorderDragEvent(event: React.DragEvent): boolean {
  const types = [...event.dataTransfer.types];
  if (!types.includes("application/vnd.code.tree.item")) return false;
  return !types.some((kind) => kind !== "application/vnd.code.tree.item" && kind.startsWith("application/"));
}

/** 👁️ Fixed overlay showing where a tree reorder drop will land: the rectangle of the row the drop takes, as the active place of the drag.
 * @see ../../../🔨️modules/🫳️pointer-drag/places.ts `treeDropBand` */
export function TreeReorderDropPreview(props: { readonly preview: { readonly targetId: string; readonly position: TreeDropPosition } | null }): React.ReactElement | null {
  const [frame, setFrame] = reactHostPort.useState<DOMRect | null>(null);
  const shellScope = useShellScopeOptional();
  reactHostPort.useLayoutEffect(() => {
    if (!props.preview || typeof document === "undefined") {
      setFrame(null);
      return;
    }
    const searchRoot: ParentNode = shellScope?.rootRef.current ?? document;
    const row = searchRoot.querySelector(`[id=${JSON.stringify(props.preview.targetId)}]`);
    setFrame(row?.getBoundingClientRect() ?? null);
  }, [props.preview, shellScope]);
  const portalTarget = useShellFloatingSurfaceHost();
  if (!props.preview || !frame || !portalTarget) return null;
  const band = treeDropBand({ left: frame.left, top: frame.top, right: frame.right, bottom: frame.bottom }, props.preview.position);
  return createPortal(
    <div data-slot="tree-drop-preview" aria-hidden="true" {...dropPlaceAttributes("active")} className="pointer-events-none fixed z-tutorial" style={{ left: band.left, top: band.top, width: band.right - band.left, height: band.bottom - band.top }} />,
    portalTarget,
  );
}

export interface TreeReorderMove {
  readonly itemId: string;
  readonly fromParentId: string;
  readonly toParentId: string;
  readonly index: number;
  readonly position: TreeDropPosition;
}

export interface TreeReorderControllerOptions {
  readonly onMove: (move: TreeReorderMove) => void;
  readonly resolveParentId?: (item: TreeDataItem) => string | undefined;
}

/** 🔨️ Builds a {@link TreeDragAndDropController} that emits cross-container reorder moves. */
export function treeReorderDragController(options: TreeReorderControllerOptions): TreeDragAndDropController {
  return {
    handleDrop: ({ target, targetKind, sourceItems, dropPosition }) => {
      const sourceItem = sourceItems[0];
      if (!sourceItem || targetKind !== "item") return;
      const targetItem = target as TreeDataItem;
      const fromParentId = options.resolveParentId?.(sourceItem) ?? sourceItem.id.split(":")[0] ?? "";
      const toParentId = options.resolveParentId?.(targetItem) ?? targetItem.id.split(":")[0] ?? "";
      const position = dropPosition ?? "inside";
      const index = position === "before" ? 0 : position === "after" ? Number.MAX_SAFE_INTEGER : 0;
      options.onMove({ itemId: sourceItem.id, fromParentId, toParentId, index, position });
    },
  };
}

export interface UseTreeReorderResult {
  readonly dropIndicatorId: string | null;
  readonly dropPosition: TreeDropPosition | null;
  readonly dragController: TreeDragAndDropController;
}

/** 🪝️ Hook wiring tree reorder callbacks to drop-position aware drag handling. */
export function useTreeReorder(onMove: (move: TreeReorderMove) => void, resolveParentId?: (item: TreeDataItem) => string | undefined): UseTreeReorderResult {
  const dropStateRef = reactHostPort.useRef<{ id: string | null; position: TreeDropPosition | null }>({ id: null, position: null });
  const [, bump] = reactHostPort.useState(0);
  const dragController = reactHostPort.useMemo(
    () =>
      treeReorderDragController({
        onMove,
        resolveParentId,
      }),
    [onMove, resolveParentId],
  );
  return {
    dropIndicatorId: dropStateRef.current.id,
    dropPosition: dropStateRef.current.position,
    dragController,
  };
}

export const CATALOGUE_DRAG_MIME = "application/x-semio-catalogue-item";

type CataloguePointerDragData = { readonly payload: string; readonly types: readonly string[] };
type CatalogueTransfer = { readonly payload: string; readonly pointer?: { id: number; data: CataloguePointerDragData } };

const standalone = {};
const active = new WeakMap<object, CatalogueTransfer>();
const released = new WeakMap<PointerEvent, { owner: object; data: CataloguePointerDragData }>();
const cancellations = new WeakMap<object, Set<() => void>>();
let nativeOwner: object | undefined;

/** 📚️ Read only this editor's catalogue and retain a completed payload for the exact release event. */
export function catalogueDragFor(owner: object = standalone) {
  return {
    payload: () => active.get(owner)?.payload ?? null,
    acceptsNative: () => !active.get(owner)?.pointer && (!nativeOwner || nativeOwner === owner),
    pointer(event?: PointerEvent): CataloguePointerDragData | null {
      const completed = event && released.get(event);
      if (completed) return completed.owner === owner ? completed.data : null;
      const pointer = active.get(owner)?.pointer;
      return pointer && (!event || event.pointerId === pointer.id) ? pointer.data : null;
    },
    onCancel(listener: () => void) {
      const listeners = cancellations.get(owner) ?? new Set<() => void>();
      cancellations.set(owner, listeners);
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
  };
}

/** 🪟️ All windows in a shell share its catalogue source. */
export function useCatalogueDrag() {
  const owner = useShellScopeOptional()?.rootRef;
  return reactHostPort.useMemo(() => catalogueDragFor(owner), [owner]);
}

/** 🧹️ Retire only the transfer that is still held by this source. */
function retireCatalogue(owner: object, transfer: CatalogueTransfer, release?: PointerEvent): void {
  if (active.get(owner) !== transfer) return;
  active.delete(owner);
  if (!transfer.pointer && nativeOwner === owner) nativeOwner = undefined;
  if (transfer.pointer && release && transfer.pointer.id === release.pointerId) {
    released.set(release, { owner, data: transfer.pointer.data });
  } else {
    cancellations.get(owner)?.forEach(listener => listener());
  }
}

/** 📖️ {@link TreeDragAndDropController} for catalogue rows carrying encoded payloads. */
export function catalogueTreeDragController(mime: string = CATALOGUE_DRAG_MIME): TreeDragAndDropController {
  let finish: ((event?: PointerEvent) => void) | undefined;
  const start = (owner: object = standalone, transfer: CatalogueTransfer) => {
    finish?.();
    const previous = active.get(owner);
    if (previous) retireCatalogue(owner, previous);
    active.set(owner, transfer);
    if (!transfer.pointer) nativeOwner = owner;
    finish = event => {
      finish = undefined;
      retireCatalogue(owner, transfer, event);
    };
  };
  const readEncoded = (dragData: Record<string, string> | undefined): string | undefined => {
    const payload = dragData?.[mime];
    return payload?.trim() ? payload : undefined;
  };
  return {
    pointerPaletteDrag: {
      readEncodedDragPayload: readEncoded,
      begin: (payload, types, id, owner) => start(owner, { payload, pointer: { id, data: { payload, types: [...types] } } }),
      cancel: () => finish?.(),
    },
    onDragStart: ({ sourceItem, owner }) => {
      const payload = readEncoded(sourceItem.dragData);
      if (payload && !finish) start(owner, { payload });
    },
    onDragEnd: ({ pointerRelease }) => finish?.(pointerRelease),
    handleDrop: ({ data, target, targetKind, dropPosition }) => {
      const encoded = readEncoded(data);
      if (!encoded) return;
      const payload = JSON.parse(encoded) as Record<string, unknown>;
      if (targetKind === "item" && typeof (target as TreeDataItem).onClick === "function") {
        (target as TreeDataItem).onClick?.({} as React.MouseEvent, {
          path: [],
          selectedIds: [],
          sectionId: "catalogue",
        });
      }
      void payload;
      void dropPosition;
    },
  };
}
