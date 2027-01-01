// #region 🧲️Header
// 💻️ framework/ui/elements/🪵️Tree/component.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// 2026 Kinan Sarakbi <kinan.sarak@gmail.com>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
// #endregion 🧲️Header

import { isUiTypingTarget } from "../🔍️WindowSearch/🟦️.tsx";
import type { TreeWindowRowExtent } from "@semio-tech/framework-manifest/ui-contract-and-canvas-types";
import { treeOwns, treeElementById } from "./ownership.ts";
import { retainTreeWindowFocus } from "./🎯️focus/🟦️.ts";

/** 📏️ Re-exported from the UI contract because this element's whole window API is stated in it — a consumer of `TreeDataWindow`/`TreeWindowContainerMeasure` must be able to name the token without reaching past this module. */
export type { TreeWindowRowExtent };
import * as React from "react";
import { applyRovingTabindexV1, handleTreeKeyDownV1 } from "./⌨️roving/🟦️.ts";
import { STYLING_DOM, uiSpacingLen } from "@semio-tech/ui-styling";
export { uiSpacingLen };
// 🧱️core: reactHostPort imported directly from 🫀️core/Ports, NOT via the barrel — this component calls
// reactHostPort.createContext/.useState at module top level, which requires a non-circular import (see
// 🧱️elements/🔌️Ports/🟦️.tsx's header comment for why the barrel import caused a real bug).
import { reactHostPort } from "../🔌️Ports/⚛️react/🟦️.ts";
import type { UiLabel } from "../🎗️UiLabel/🟦️.tsx";
import { beginNativeDragGhost } from "../../🔨️modules/🫳️pointer-drag/🟦️.tsx";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { FlowProvider } from "../../🔨️modules/🧭️flow-direction-context/🟦️.tsx";
import { TREE_SECTION_REORDER_MIME } from "../../🔨️modules/🧲️panel-dock/🟦️.tsx";
import { useShellScopeOptional } from "../🐚️ShellScope/🟦️.tsx";
import { usePanelGhost, interactionMergeFromModifiers } from "../👻️PanelGhost/🟦️.tsx";
import { DocumentIcon, FolderIcon } from "../🔣️Icons/🟦️.tsx";
// 🕹️wave-0: imported directly from the module's own source (see react/🟦️.tsx's header comment on
// this same import for why not via `@semio-tech/framework`'s barrel).

import { TreeContext, detailPanelIndentPx } from "./📏️row-alignment/🟦️.tsx";
import { EMPTY_TREE_SECTIONS, TreeDataRenderingContext, type TreeDataRenderingContextValue, type TreeItemProps, type TreeRootProps, getTreeItemLoadingId, getTreeSectionStateId, getTreeItemStateId, getTreeSectionItems, getTreeSectionLoadingId, mergeTreeSectionOrder, treeDefaultDragMimeKind, type FileTreeNode, type TreeFilesProps } from "./🧩️props/🟦️.ts";
export type { FileTreeNode, TreeFilesProps } from "./🧩️props/🟦️.ts";
import { TreeStateProvider, hasNonEmptyChildren, useTreeOpenState } from "./🌿️state/🟦️.tsx";
import type { TreeDataItem, TreeDataSection } from "./📋️data/🟦️.ts";
import { TreeHighlightContext, TreeSelectionContext, collectTreeItemMap, createTreeHighlightStore, createTreeSelectionStore, getTreeNextSelectionState, normalizeTreeSelectedIds } from "./🎚️selection/🟦️.ts";
import { type TreeDropPosition, TreeReorderDropPreview, isTreeReorderDragEvent, resolveTreeDropPosition, treeForeignDropMime, treeRowAcceptsDrop, treeRowNests } from "./🧲️drag-drop/🟦️.tsx";
import { getTreeItemOrderedIds } from "./🎨️chrome/🟦️.tsx";
import { getTreeDropData } from "./📄️row/🟦️.tsx";
import { useTreeHoverPathRootHandlers, useTreeSelectionPathSync } from "./🧷️path-marking/🟦️.ts";
import { TreeHoverPathRefreshContext } from "./🌲️branch/🟦️.tsx";
import { useSharedBorderFrameRef } from "../🗂️WindowChrome/shared-border.ts";
import { type TreeComponent, TreeDataSectionView } from "./🪢️views/🟦️.tsx";
import { TREE_SEARCH_MIN_ROWS, searchTree, treeIsWindowed, treeRowCount } from "./🔎️search/🟦️.ts";
import { TreeSearchBox } from "./🔎️search/🎛️box/🟦️.tsx";

/** 👆️ The row height of a `touch` tree: 44 px (WCAG 2.5.5), the twin of the Rust `TREE_ROW_TOUCH_MIN_PX`; a theme whose workbench row is taller keeps it. */
const TREE_TOUCH_ROW_LENGTH = "max(44px, var(--size-workbench))";

/** 🚫 Row controls that keep their own pointer behaviour and never start a palette drag from the row surface. */
const PALETTE_SURFACE_DRAG_EXCLUDED_SELECTOR = 'input, select, textarea, [data-slot="tree-header-actions"], [data-slot="tree-branch-nav"]';

export const Tree = (({
  className = "",
  label,
  presentation = "standard",
  scrollRows = false,
  showLines = true,
  sections,
  selectionMode = "single",
  selectedIds: controlledSelectedIds,
  defaultSelectedIds = [],
  onSelectionChange,
  highlightedIds: controlledHighlightedIds = [],
  dragAndDropController,
  emptyState,
  indentMultiplier = 1,
  direction = "down",
  openStates,
  onOpenStateChange,
  sortableSections: sortableSectionsProp,
  onSectionsReorder,
  children,
}: TreeRootProps & { children?: React.ReactNode }) => {
  if (hasNonEmptyChildren(children)) {
    throw new Error("Tree only accepts section data through the sections prop.");
  }
  const panelGhost = usePanelGhost();
  const dragOwner = useShellScopeOptional()?.rootRef;
  const [localQuery, setLocalQuery] = reactHostPort.useState("");
  const [renamingId, setRenamingId] = reactHostPort.useState<string | null>(null);
  const [sectionItemsById, setSectionItemsById] = reactHostPort.useState<Record<string, TreeDataItem[]>>({});
  const [itemItemsById, setItemItemsById] = reactHostPort.useState<Record<string, TreeDataItem[]>>({});
  const [loadingById, setLoadingById] = reactHostPort.useState<Record<string, boolean>>({});
  const [uncontrolledSelectedIds, setUncontrolledSelectedIds] = reactHostPort.useState<string[]>(() => normalizeTreeSelectedIds(defaultSelectedIds, selectionMode));
  const [draggedIds, setDraggedIds] = reactHostPort.useState<string[]>([]);
  const [dropPreview, setDropPreview] = reactHostPort.useState<{ targetId: string; position: TreeDropPosition } | null>(null);
  const [draggedSectionId, setDraggedSectionId] = reactHostPort.useState<string | null>(null);
  const resolvedSections = sections ?? EMPTY_TREE_SECTIONS;
  const sortableSections = sortableSectionsProp ?? resolvedSections.length > 1;
  const [sectionOrderIds, setSectionOrderIds] = reactHostPort.useState<readonly string[]>(() => resolvedSections.map((section) => section.id));
  reactHostPort.useEffect(() => {
    setSectionOrderIds((previous) => {
      const merged = mergeTreeSectionOrder(previous, resolvedSections).map((section) => section.id);
      if (merged.length === previous.length && merged.every((id, index) => id === previous[index])) return previous;
      return merged;
    });
  }, [resolvedSections]);
  const orderedByPreference = reactHostPort.useMemo(() => mergeTreeSectionOrder(sectionOrderIds, resolvedSections), [resolvedSections, sectionOrderIds]);
  const suppressPaletteClickRef = reactHostPort.useRef(false);
  const palettePointerGestureRef = reactHostPort.useRef<{ pending: boolean; dragging: boolean; encoded: string | null; types: readonly string[]; startX: number; startY: number; target: EventTarget | null }>({
    pending: false,
    dragging: false,
    encoded: null,
    types: [],
    startX: 0,
    startY: 0,
    target: null,
  });
  const palettePointerWindowCleanupRef = reactHostPort.useRef<(() => void) | null>(null);
  const clearPalettePointerWindowListeners = reactHostPort.useCallback(() => {
    palettePointerWindowCleanupRef.current?.();
    palettePointerWindowCleanupRef.current = null;
  }, []);
  const cancelPalettePointerRef = reactHostPort.useRef<(() => void) | null>(null);
  reactHostPort.useEffect(() => () => cancelPalettePointerRef.current?.(), []);
  const anchorIdRef = reactHostPort.useRef<string | undefined>(normalizeTreeSelectedIds(defaultSelectedIds, selectionMode)[0]);
  const resolvedSelectedIds = reactHostPort.useMemo(() => normalizeTreeSelectedIds(controlledSelectedIds ?? uncontrolledSelectedIds, selectionMode), [controlledSelectedIds, uncontrolledSelectedIds, selectionMode]);
  const [selectionStore] = reactHostPort.useState(createTreeSelectionStore);
  const selectionStoreRef = reactHostPort.useRef(selectionStore);
  selectionStoreRef.current = selectionStore;
  const [highlightStore] = reactHostPort.useState(createTreeHighlightStore);
  const resolvedHighlightedIds = reactHostPort.useMemo(() => normalizeTreeSelectedIds(controlledHighlightedIds, "multiple"), [controlledHighlightedIds]);

  reactHostPort.useEffect(() => {
    selectionStore.setSelectedIds(resolvedSelectedIds);
  }, [resolvedSelectedIds, selectionStore]);

  reactHostPort.useLayoutEffect(() => {
    highlightStore.setHighlightedIds(resolvedHighlightedIds);
  }, [highlightStore, resolvedHighlightedIds]);

  reactHostPort.useEffect(() => {
    setSectionItemsById((previous) => (Object.keys(previous).length === 0 ? previous : {}));
  }, [resolvedSections]);

  const itemMap = reactHostPort.useMemo(() => {
    const map: Record<string, TreeDataItem> = {};
    resolvedSections.forEach((section) => {
      collectTreeItemMap(getTreeSectionItems(section, sectionItemsById), map);
    });
    Object.values(itemItemsById).forEach((items) => {
      collectTreeItemMap(items, map);
    });
    return map;
  }, [itemItemsById, resolvedSections, sectionItemsById]);

  const updateSelection = reactHostPort.useCallback(
    (nextSelectedIds: string[]) => {
      const normalizedIds = normalizeTreeSelectedIds(nextSelectedIds, selectionMode);
      if (controlledSelectedIds === undefined) {
        setUncontrolledSelectedIds(normalizedIds);
      }
      onSelectionChange?.(normalizedIds, normalizedIds.map((id) => itemMap[id]).filter((item):item is TreeDataItem=>item!==undefined));
    },
    [controlledSelectedIds, itemMap, onSelectionChange, selectionMode],
  );

  const loadSectionItems = reactHostPort.useCallback(
    async (section: TreeDataSection) => {
      if (!section.getItems || section.items !== undefined || sectionItemsById[section.id] !== undefined || loadingById[getTreeSectionLoadingId(section.id)]) {
        return;
      }
      setLoadingById((previousItems) => ({ ...previousItems, [getTreeSectionLoadingId(section.id)]: true }));
      try {
        const nextItems = await section.getItems();
        setSectionItemsById((previousItems) => ({ ...previousItems, [section.id]: nextItems }));
      } finally {
        setLoadingById((previousItems) => ({ ...previousItems, [getTreeSectionLoadingId(section.id)]: false }));
      }
    },
    [loadingById, sectionItemsById],
  );

  const loadItemItems = reactHostPort.useCallback(
    async (item: TreeDataItem) => {
      if (!item.getItems || itemItemsById[item.id] !== undefined || loadingById[getTreeItemLoadingId(item.id)]) {
        return;
      }
      setLoadingById((previousItems) => ({ ...previousItems, [getTreeItemLoadingId(item.id)]: true }));
      try {
        const nextItems = await item.getItems();
        setItemItemsById((previousItems) => ({ ...previousItems, [item.id]: nextItems }));
      } finally {
        setLoadingById((previousItems) => ({ ...previousItems, [getTreeItemLoadingId(item.id)]: false }));
      }
    },
    [itemItemsById, loadingById],
  );

  const handleDragOver = reactHostPort.useCallback((event: React.DragEvent<HTMLDivElement>) => {
    event.preventDefault();
    const types = [...event.dataTransfer.types];
    const acceptsCopy = event.dataTransfer.effectAllowed === "copy" || types.some((kind) => kind !== treeDefaultDragMimeKind && kind.startsWith("application/"));
    event.dataTransfer.dropEffect = acceptsCopy ? "copy" : "move";
  }, []);

  const handleDragOverItem = reactHostPort.useCallback(
    (event: React.DragEvent<HTMLDivElement>, item: TreeDataItem) => {
      const mime = dragAndDropController?.rowReorderMime;
      const foreignKind = mime ? treeForeignDropMime([...event.dataTransfer.types], mime) : undefined;
      if (mime && foreignKind) {
        event.preventDefault();
        event.stopPropagation();
        const position = resolveTreeDropPosition(event, treeRowNests(item.dragData, mime));
        const accepts = position !== "inside" && Boolean(item.dragData?.[mime]);
        event.dataTransfer.dropEffect = accepts ? "copy" : "none";
        setDropPreview((previous) => !accepts ? null : previous?.targetId === item.id && previous.position === position ? previous : { targetId: item.id, position });
        return;
      }
      if (mime && event.dataTransfer.types.includes(mime)) {
        event.preventDefault();
        event.stopPropagation();
        const position = resolveTreeDropPosition(event, treeRowNests(item.dragData, mime));
        const accepts = treeRowAcceptsDrop(item.dragData, mime, position) && !draggedIds.includes(item.id);
        event.dataTransfer.dropEffect = accepts ? "move" : "none";
        setDropPreview((previous) => !accepts ? null : previous?.targetId === item.id && previous.position === position ? previous : { targetId: item.id, position });
        return;
      }
      handleDragOver(event);
      if (isTreeReorderDragEvent(event)) {
        const position = resolveTreeDropPosition(event);
        setDropPreview((previous) => (previous?.targetId === item.id && previous.position === position ? previous : { targetId: item.id, position }));
        return;
      }
      setDropPreview(null);
    },
    [dragAndDropController?.rowReorderMime, draggedIds, handleDragOver],
  );

  const handleSelectItem = reactHostPort.useCallback(
    (event: React.MouseEvent, item: TreeDataItem, section: TreeDataSection, path: string[]) => {
      if (suppressPaletteClickRef.current) {
        suppressPaletteClickRef.current = false;
        return;
      }
      const currentSelectedIds = selectionStoreRef.current.getSelectedIds();
      const orderedIds = getTreeItemOrderedIds(resolvedSections, sectionItemsById, itemItemsById);
      const merge = interactionMergeFromModifiers(event);
      const nextSelection = getTreeNextSelectionState({
        selectionMode,
        selectedIds: currentSelectedIds,
        orderedIds,
        targetId: item.id,
        anchorId: anchorIdRef.current,
        additiveKey: merge === "invertive",
        rangeKey: merge === "range",
      });
      anchorIdRef.current = nextSelection.anchorId;
      updateSelection(nextSelection.selectedIds);
      item.onClick?.(event, { path, selectedIds: nextSelection.selectedIds, sectionId: section.id });
    },
    [itemItemsById, resolvedSections, sectionItemsById, selectionMode, updateSelection],
  );

  const { treeRootRef, handleTreePointerOver, handleTreePointerLeave, refreshTreeHoverPath } = useTreeHoverPathRootHandlers();
  const finishRename = reactHostPort.useCallback((item: TreeDataItem, name: string | null, refocus: boolean) => {
    const root = treeRootRef.current;
    const previous = root?.ownerDocument.activeElement;
    setRenamingId(null);
    if (name !== null) item.rename?.commit(name);
    if (refocus && root) requestAnimationFrame(() => {
      const active = root.ownerDocument.activeElement;
      if (root.isConnected && (!active || active === root.ownerDocument.body || active === previous)) treeElementById(root, item.id)?.focus();
    });
  }, [treeRootRef]);

  const handleDoubleClickItem = reactHostPort.useCallback((event: React.MouseEvent, item: TreeDataItem, section: TreeDataSection, path: string[]) => {
    if (item.rename && !item.onDoubleClick && !item.disabled) {
      event.stopPropagation();
      setRenamingId(item.id);
      return;
    }
    item.onDoubleClick?.(event, { path, selectedIds: selectionStoreRef.current.getSelectedIds(), sectionId: section.id });
  }, []);

  const nativeDragEnd = reactHostPort.useRef<(() => void) | null>(null);
  const finishNativeDrag = reactHostPort.useCallback(() => {
    const finish = nativeDragEnd.current;
    nativeDragEnd.current = null;
    finish?.();
  }, []);
  reactHostPort.useEffect(() => finishNativeDrag, [finishNativeDrag]);

  const handleDragStart = reactHostPort.useCallback(
    (event: React.DragEvent<HTMLDivElement>, item: TreeDataItem, section: TreeDataSection) => {
      event.stopPropagation();
      finishNativeDrag();
      const currentSelectedIds = selectionStoreRef.current.getSelectedIds();
      const reorderMime = dragAndDropController?.rowReorderMime;
      const nextDraggedIds = !reorderMime && currentSelectedIds.includes(item.id) ? [...currentSelectedIds] : [item.id];
      const sourceItems = nextDraggedIds.map((id) => itemMap[id]).filter((item):item is TreeDataItem=>item!==undefined);
      setDraggedIds(nextDraggedIds);
      event.dataTransfer.effectAllowed = "move";
      event.dataTransfer.setData(treeDefaultDragMimeKind, JSON.stringify(nextDraggedIds));
      const customData = dragAndDropController?.getDragData?.({ items: sourceItems, sourceItem: item, section }) ?? item.dragData;
      Object.entries(customData ?? {}).forEach(([kind, value]) => {
        event.dataTransfer.setData(kind, value);
      });
      beginNativeDragGhost(event, typeof item.label === "string" ? item.label : typeof item.label === "number" ? String(item.label) : item.id, { hideSource: false });
      if (customData && Object.keys(customData).length > 0 && !(reorderMime && customData[reorderMime])) {
        event.dataTransfer.effectAllowed = "copy";
        panelGhost?.begin(event.currentTarget);
      }
      const source = { items: sourceItems, sourceItem: item, section };
      nativeDragEnd.current = () => {
        dragAndDropController?.onDragEnd?.(source);
        panelGhost?.end();
      };
      dragAndDropController?.onDragStart?.({ ...source, owner: dragOwner });
    },
    [dragAndDropController, dragOwner, finishNativeDrag, itemMap, panelGhost],
  );

  const handleDragEnd = reactHostPort.useCallback(
    (_event: React.DragEvent<HTMLDivElement>, _item: TreeDataItem, _section: TreeDataSection) => {
      finishNativeDrag();
      setDraggedIds([]);
      setDropPreview(null);
    },
    [finishNativeDrag],
  );

  const handleDrop = reactHostPort.useCallback(
    (event: React.DragEvent<HTMLDivElement>, target: TreeDataItem | TreeDataSection, targetKind: "item" | "section", section: TreeDataSection) => {
      event.preventDefault();
      const data = getTreeDropData(event);
      const reorderMime = dragAndDropController?.rowReorderMime;
      const dropPosition = targetKind === "item" ? resolveTreeDropPosition(event, treeRowNests("dragData" in target ? target.dragData : undefined, reorderMime)) : undefined;
      const reorderDrop = reorderMime && data[reorderMime] && "dragData" in target && target.dragData?.[reorderMime];
      if (reorderDrop) event.stopPropagation();
      if (!reorderDrop && "onDropData" in target && target.onDropData) {
        event.stopPropagation();
        delete data[treeDefaultDragMimeKind];
        target.onDropData(data);
      } else if (dragAndDropController?.handleDrop) {
        let sourceIds = draggedIds;
        if (!sourceIds.length && data[treeDefaultDragMimeKind]) {
          try {
            const ids: unknown = JSON.parse(data[treeDefaultDragMimeKind]);
            if (Array.isArray(ids)) sourceIds = ids.filter((id): id is string => typeof id === "string");
          } catch { sourceIds = []; }
        }
        dragAndDropController.handleDrop({
          target, targetKind, data,
          sourceItems: sourceIds.map(id => itemMap[id]).filter((item): item is TreeDataItem => item !== undefined),
          section, dropPosition,
        });
      }
      setDraggedIds([]);
      setDropPreview(null);
    },
    [dragAndDropController, draggedIds, itemMap],
  );

  const resolveItemDragData = reactHostPort.useCallback(
    (treeItem: TreeDataItem, treeSection: TreeDataSection) => dragAndDropController?.getDragData?.({ items: [treeItem], sourceItem: treeItem, section: treeSection }) ?? treeItem.dragData,
    [dragAndDropController],
  );

  const buildPalettePointerProps = reactHostPort.useCallback(
    (item: TreeDataItem, section: TreeDataSection): Pick<TreeItemProps, "onPointerDown"> => {
      const palettePointer = dragAndDropController?.pointerPaletteDrag;
      if (!palettePointer) {
        return {};
      }
      const beginPalettePointerDrag = (pointerId: number): void => {
        const gesture = palettePointerGestureRef.current;
        if (!gesture.pending || !gesture.encoded) {
          return;
        }
        gesture.pending = false;
        gesture.dragging = true;
        suppressPaletteClickRef.current = true;
        palettePointer.begin(gesture.encoded, gesture.types, pointerId, dragOwner);
        panelGhost?.begin(gesture.target);
        dragAndDropController?.onDragStart?.({ items: [item], sourceItem: item, section });
      };
      const finishPalettePointerGesture = (): void => {
        cancelPalettePointerRef.current = null;
        clearPalettePointerWindowListeners();
        if (palettePointerGestureRef.current.dragging) {
          suppressPaletteClickRef.current = true;
          panelGhost?.end();
        }
        palettePointerGestureRef.current = { pending: false, dragging: false, encoded: null, types: [], startX: 0, startY: 0, target: null };
      };
      return {
        onPointerDown: (event) => {
          if (event.button !== 0 || (event.target instanceof Element && event.target.closest(PALETTE_SURFACE_DRAG_EXCLUDED_SELECTOR))) {
            return;
          }
          const dragData = resolveItemDragData(item, section);
          if (!dragData) {
            return;
          }
          const encoded = palettePointer.readEncodedDragPayload(dragData);
          if (!encoded) {
            return;
          }
          if (palettePointerGestureRef.current.pending || palettePointerGestureRef.current.dragging) return;
          const pointerId = event.pointerId;
          palettePointerGestureRef.current = { pending: true, dragging: false, encoded, types: Object.keys(dragData), startX: event.clientX, startY: event.clientY, target: event.currentTarget };
          event.preventDefault();
          event.stopPropagation();
          const onWindowPointerMove = (moveEvent: PointerEvent): void => {
            if (moveEvent.pointerId !== pointerId) return;
            const gesture = palettePointerGestureRef.current;
            if (!gesture.pending && !gesture.dragging) {
              return;
            }
            const deltaX = moveEvent.clientX - gesture.startX;
            const deltaY = moveEvent.clientY - gesture.startY;
            if (gesture.pending && deltaX * deltaX + deltaY * deltaY < 36) {
              return;
            }
            beginPalettePointerDrag(pointerId);
          };
          const onWindowPointerUp = (pointerRelease: PointerEvent): void => {
            if (pointerRelease.pointerId !== pointerId) return;
            if (palettePointerGestureRef.current.pending) {
              finishPalettePointerGesture();
              return;
            }
            if (palettePointerGestureRef.current.dragging) {
              dragAndDropController?.onDragEnd?.({ items: [item], sourceItem: item, section, pointerRelease });
            }
            finishPalettePointerGesture();
          };
          const onWindowPointerCancel = (event?: Event): void => {
            if (event && "pointerId" in event && event.pointerId !== pointerId) return;
            if (palettePointerGestureRef.current.dragging) {
              palettePointer.cancel();
              dragAndDropController?.onDragEnd?.({ items: [item], sourceItem: item, section });
            }
            finishPalettePointerGesture();
          };
          cancelPalettePointerRef.current = onWindowPointerCancel;
          window.addEventListener("pointermove", onWindowPointerMove);
          window.addEventListener("pointerup", onWindowPointerUp, true);
          window.addEventListener("pointercancel", onWindowPointerCancel, true);
          window.addEventListener("blur", onWindowPointerCancel);
          palettePointerWindowCleanupRef.current = () => {
            window.removeEventListener("pointermove", onWindowPointerMove);
            window.removeEventListener("pointerup", onWindowPointerUp, true);
            window.removeEventListener("pointercancel", onWindowPointerCancel, true);
            window.removeEventListener("blur", onWindowPointerCancel);
          };
        },
      };
    },
    [clearPalettePointerWindowListeners, dragAndDropController, dragOwner, panelGhost, resolveItemDragData],
  );

  const handleDropOnItem = reactHostPort.useCallback(
    (event: React.DragEvent<HTMLDivElement>, item: TreeDataItem, section: TreeDataSection) => {
      handleDrop(event, item, "item", section);
    },
    [handleDrop],
  );

  const handleDropOnSection = reactHostPort.useCallback(
    (event: React.DragEvent<HTMLDivElement>, section: TreeDataSection) => {
      handleDrop(event, section, "section", section);
    },
    [handleDrop],
  );

  const handleSectionDragStart = reactHostPort.useCallback((event: React.DragEvent<HTMLDivElement>, section: TreeDataSection) => {
    event.dataTransfer.effectAllowed = "move";
    event.dataTransfer.setData(TREE_SECTION_REORDER_MIME, section.id);
    beginNativeDragGhost(event, typeof section.label === "string" ? section.label : section.id, { hideSource: false });
    setDraggedSectionId(section.id);
  }, []);

  const handleSectionDragEnd = reactHostPort.useCallback(() => {
    setDraggedSectionId(null);
  }, []);

  const handleSectionDragOver = reactHostPort.useCallback((event: React.DragEvent<HTMLDivElement>) => {
    if (event.dataTransfer.types.includes(TREE_SECTION_REORDER_MIME)) {
      event.preventDefault();
      event.dataTransfer.dropEffect = "move";
    }
  }, []);

  const handleSectionDrop = reactHostPort.useCallback(
    (event: React.DragEvent<HTMLDivElement>, targetSection: TreeDataSection) => {
      if (!event.dataTransfer.types.includes(TREE_SECTION_REORDER_MIME)) return;
      event.preventDefault();
      event.stopPropagation();
      const sourceId = event.dataTransfer.getData(TREE_SECTION_REORDER_MIME) || draggedSectionId;
      setDraggedSectionId(null);
      if (!sourceId || sourceId === targetSection.id) return;
      setSectionOrderIds((previous) => {
        const current = mergeTreeSectionOrder(previous, resolvedSections).map((section) => section.id);
        const fromIndex = current.indexOf(sourceId);
        const toIndex = current.indexOf(targetSection.id);
        if (fromIndex < 0 || toIndex < 0) return previous;
        const next = [...current];
        const [moved] = next.splice(fromIndex, 1);
        if (!moved) return previous;
        next.splice(toIndex, 0, moved);
        onSectionsReorder?.(next);
        return next;
      });
    },
    [draggedSectionId, onSectionsReorder, resolvedSections],
  );

  const treeRootContext = reactHostPort.useMemo(() => ({ level: 0, isLastAtLevel: [], showLines, isTree: true, indentMultiplier, direction }), [showLines, indentMultiplier, direction]);
  const treeDataRenderingLatest = reactHostPort.useRef<TreeDataRenderingContextValue | null>(null);
  treeDataRenderingLatest.current = {
    renamingId, finishRename, sectionItemsById, itemItemsById, loadingById, dragAndDropController, loadSectionItems, loadItemItems, handleSelectItem, handleDoubleClickItem, handleDragStart, handleDragEnd, handleDropOnItem, handleDropOnSection, handleDragOver, handleDragOverItem, draggedIds, dropPreview, buildPalettePointerProps, sortableSections, draggedSectionId, handleSectionDragStart, handleSectionDragEnd, handleSectionDragOver, handleSectionDrop,
  };
  const treeDataRenderingValue = reactHostPort.useMemo<TreeDataRenderingContextValue>(() => {
    const latest = (): TreeDataRenderingContextValue => treeDataRenderingLatest.current!;
    return {
      renamingId,
      finishRename: (...args) => latest().finishRename(...args),
      sectionItemsById, itemItemsById, loadingById, dragAndDropController, draggedIds, dropPreview, sortableSections, draggedSectionId,
      loadSectionItems: (...args) => latest().loadSectionItems(...args),
      loadItemItems: (...args) => latest().loadItemItems(...args),
      handleSelectItem: (...args) => latest().handleSelectItem(...args),
      handleDoubleClickItem: (...args) => latest().handleDoubleClickItem(...args),
      handleDragStart: (...args) => latest().handleDragStart(...args),
      handleDragEnd: (...args) => latest().handleDragEnd(...args),
      handleDropOnItem: (...args) => latest().handleDropOnItem(...args),
      handleDropOnSection: (...args) => latest().handleDropOnSection(...args),
      handleDragOver: (...args) => latest().handleDragOver(...args),
      handleDragOverItem: (...args) => latest().handleDragOverItem(...args),
      buildPalettePointerProps: (...args) => latest().buildPalettePointerProps(...args),
      handleSectionDragStart: (...args) => latest().handleSectionDragStart(...args),
      handleSectionDragEnd: (...args) => latest().handleSectionDragEnd(...args),
      handleSectionDragOver: (...args) => latest().handleSectionDragOver(...args),
      handleSectionDrop: (...args) => latest().handleSectionDrop(...args),
    };
  }, [renamingId, sectionItemsById, itemItemsById, loadingById, dragAndDropController, draggedIds, dropPreview, sortableSections, draggedSectionId]);

  useTreeSelectionPathSync(treeRootRef, resolvedSelectedIds);
  React.useEffect(() => {
    const root = treeRootRef.current;
    if (root === null) return undefined;
    const sync = () => applyRovingTabindexV1(root, root.contains(document.activeElement) && document.activeElement instanceof HTMLElement ? document.activeElement.closest<HTMLElement>('[role="treeitem"]') : null);
    sync();
    const observer = new MutationObserver(sync);
    observer.observe(root, { childList: true, subtree: true, attributes: true, attributeFilter: ["aria-selected", "aria-expanded", "hidden"] });
    return () => observer.disconnect();
  }, [treeRootRef]);
  const seekWindowRow = reactHostPort.useRef<ReturnType<typeof retainTreeWindowFocus>["seek"] | undefined>(undefined);
  reactHostPort.useLayoutEffect(() => {
    const root = treeRootRef.current;
    if (!root) return undefined;
    const windowFocus = retainTreeWindowFocus(root);
    seekWindowRow.current = windowFocus.seek;
    return () => {
      seekWindowRow.current = undefined;
      windowFocus.dispose();
    };
  }, [treeRootRef]);

  const directedSections = direction === "up" ? [...orderedByPreference].reverse() : orderedByPreference;
  const searchable = !treeIsWindowed(resolvedSections) && treeRowCount(resolvedSections) >= TREE_SEARCH_MIN_ROWS;
  const found = reactHostPort.useMemo(() => (searchable && localQuery.trim() !== "" ? searchTree(directedSections, localQuery) : undefined), [directedSections, localQuery, searchable]);
  const orderedSections = found ? found.sections : directedSections;
  const foundOpenStates = found ? Object.fromEntries([...found.openSectionIds.map((id) => [getTreeSectionStateId(id), true]), ...found.openItemIds.map((id) => [getTreeItemStateId(id), true])]) : undefined;

  return (
    <FlowProvider inline="ltr">
      {searchable || localQuery !== "" ? (
        <TreeSearchBox
          query={localQuery}
          hits={found?.hits}
          onChange={setLocalQuery}
          onEnterRows={() => {
            const root = treeRootRef.current;
            if (root) applyRovingTabindexV1(root, null)?.focus();
          }}
        />
      ) : null}
      <TreeStateProvider openStates={foundOpenStates ?? openStates} onOpenStateChange={found ? undefined : onOpenStateChange}>
        <TreeContext.Provider value={treeRootContext}>
          <TreeReorderDropPreview preview={dropPreview} />
          <div
            ref={treeRootRef}
            data-slot="tree"
            data-tree-filtered={found ? "" : undefined}
            tabIndex={-1}
            data-tree-presentation={presentation}
            data-tree-direction={direction}
            {...(resolvedSections.length === 0 && emptyState ? undefined : { role: "tree", "aria-label": label, "aria-multiselectable": selectionMode === "multiple" ? true : undefined })}
            dir="auto"
            className={cn("w-full min-w-0", scrollRows ? "min-h-0 flex-1 overflow-x-hidden overflow-y-auto overscroll-contain" : "overflow-hidden", className)}
            style={{
              "--tree-row-height": presentation === "compact" ? "auto" : presentation === "touch" ? TREE_TOUCH_ROW_LENGTH : "var(--size-workbench)",
              "--tree-row-min-height": presentation === "compact" ? "calc(var(--size-tiny) * 1.5)" : presentation === "touch" ? TREE_TOUCH_ROW_LENGTH : "var(--size-workbench)",
              "--tree-row-max-height": presentation === "compact" ? "none" : presentation === "touch" ? TREE_TOUCH_ROW_LENGTH : "var(--size-workbench)",
              "--tree-label-size": presentation === "compact" ? "var(--size-tiny)" : "var(--text-xs)",
              "--tree-label-line-height": presentation === "compact" ? "1.5" : "1",
              "--tree-gutter-center": presentation === "compact" ? "50%" : presentation === "touch" ? `calc(${TREE_TOUCH_ROW_LENGTH} / 2)` : "calc(var(--size-workbench) / 2)",
              "--tree-inline-control-height": presentation === "compact" ? "var(--size-small)" : "var(--size-medium)",
              "--tree-value-justify": presentation === "compact" ? "flex-start" : "flex-end",
              "--tree-value-column": uiSpacingLen(presentation === "compact" ? STYLING_DOM.windowMeasureValueColumnUiSpacing : STYLING_DOM.controlValueColumnUiSpacing),
            } as React.CSSProperties}
            onPointerOver={handleTreePointerOver}
            onPointerLeave={handleTreePointerLeave}
            onKeyDown={(event) => {
              if (!(event.target instanceof Element) || !treeOwns(event.currentTarget, event.target)) return;
              const row = event.key === "F2" && event.target instanceof HTMLElement && !isUiTypingTarget(event.target) ? event.target.closest('[role="treeitem"]') : null;
              if (row && itemMap[row.id]?.rename && !itemMap[row.id]?.disabled) {
                event.preventDefault();
                event.stopPropagation();
                setRenamingId(row.id);
                return;
              }
              if (treeRootRef.current !== null) handleTreeKeyDownV1(treeRootRef.current, event.nativeEvent, seekWindowRow.current);
            }}
          >
            <TreeHoverPathRefreshContext.Provider value={refreshTreeHoverPath}>
              <TreeSelectionContext.Provider value={selectionStore}>
                <TreeHighlightContext.Provider value={highlightStore}>
                  <TreeDataRenderingContext.Provider value={treeDataRenderingValue}>
                    {orderedSections.map((section, sectionIndex) => (
                      <div key={section.id} data-slot="tree-section-wrapper" className="w-full min-w-0">
                        <TreeDataSectionView section={section} isLastSection={sectionIndex === orderedSections.length - 1} />
                      </div>
                    ))}
                  </TreeDataRenderingContext.Provider>
                </TreeHighlightContext.Provider>
              </TreeSelectionContext.Provider>
            </TreeHoverPathRefreshContext.Provider>
            {resolvedSections.length === 0 && emptyState ? (
              <div data-slot="tree-empty-state" dir="auto" className="w-full min-w-0">
                {emptyState}
              </div>
            ) : null}
          </div>
        </TreeContext.Provider>
      </TreeStateProvider>
    </FlowProvider>
  );
}) as TreeComponent;


interface FileTreeItemProps {
  node: FileTreeNode;
  currentPath?: string;
  onNavigate?: (path: string) => void;
  as?: "a" | "div";
}

/**
 * 📄️ FileTreeItem holds the data fields for a FileTreeItem record.
 **/
const FileTreeItem: React.FC<FileTreeItemProps> = ({ node, currentPath, onNavigate, as = "a" }) => {
  const { level, isTree, indentMultiplier } = reactHostPort.useContext(TreeContext);
  const itemId = `file-${node.path}`;
  const { open, setOpen } = useTreeOpenState(itemId, true);

  const isActive = currentPath === node.path;
  const hasChildren = node.children && node.children.length > 0;
  const Icon = node.isFolder ? FolderIcon : DocumentIcon;

  const baseClasses = "flex items-center gap-single py-single pe-medium text-sm cursor-selectable select-none transition-colors hover:bg-hover-interactive-fill";
  const stateClasses = isActive ? "bg-accent text-accent-foreground" : "text-muted-foreground hover:text-emphasized";
  const itemClasses = `${baseClasses} ${stateClasses}`;
  const handleClick = (e: React.MouseEvent) => {
    if (hasChildren) {
      e.preventDefault();
      setOpen(!open);
    }
    if (onNavigate) {
      onNavigate(node.path);
    }
  };

  const content = (
    <>
      {node.icon ? <span className="text-sm shrink-0">{node.icon}</span> : <Icon className="size-tiny shrink-0" />}
      <span className="text-sm">{node.title}</span>
    </>
  );

  const sharedProps = {
    className: itemClasses,
    "data-shared-border-cell": "",
    style: { paddingInlineStart: `${detailPanelIndentPx(level, indentMultiplier) + 12}px` },
    onClick: handleClick,
  };

  const itemElement =
    as === "a" ? (
      <a href={`/${node.path}`} {...sharedProps}>
        {content}
      </a>
    ) : (
      <div {...sharedProps}>{content}</div>
    );

  if (hasChildren && node.isFolder) {
    return (
      <>
        {itemElement}
        {open && (
          <TreeContext.Provider value={{ level: level + 1, isLastAtLevel: [], showLines: false, isTree, indentMultiplier }}>
            {node.children!.map((child, idx) => (
              <FileTreeItem key={idx} node={child} currentPath={currentPath} onNavigate={onNavigate} as={as} />
            ))}
          </TreeContext.Provider>
        )}
      </>
    );
  }

  return itemElement;
};

const TreeFiles: React.FC<TreeFilesProps> = ({ title, nodes, currentPath, onNavigate, as = "a", className = "" }) => {
  const frameRef = useSharedBorderFrameRef<HTMLDivElement>();
  return (
    <TreeStateProvider>
      <div ref={frameRef} data-slot="tree-files" data-shared-border-frame="" data-shared-border-edges="top right bottom left" data-orientation="vertical" className={`not-prose relative flex flex-col border bg-card ${className}`}>
        {title && (
          <h3 data-shared-border-cell="" className="text-lg font-semibold p-medium">
            {title}
          </h3>
        )}
        <TreeContext.Provider value={{ level: 0, isLastAtLevel: [], showLines: false, isTree: true, indentMultiplier: 1 }}>
          {nodes.map((node, idx) => (
            <FileTreeItem key={idx} node={node} currentPath={currentPath} onNavigate={onNavigate} as={as} />
          ))}
        </TreeContext.Provider>
      </div>
    </TreeStateProvider>
  );
};

Tree.Files = TreeFiles;
Tree.Section = Tree.Files;

/** 📃️ Alias for Tree.Files rendering a file tree from FileTreeNode data.
 **/
export const FileTree = TreeFiles;
export { type TreeDirection, TreeContext, TreeRowAlignmentContext, PropertyValueColumnContext, detailPanelIndentLen, detailPanelIndentPx, treeRowHeightPx, detailPanelHeaderLineCenterPx, detailPanelPropertyInlineGapPx, detailPanelPropertyStackedToInlineHysteresisPx, detailPanelPropertyRowClassName, detailPanelPropertyControlClassName, treeInspectorInnerRowClassName, treeHeaderRowClassName, treeHeaderMainClassName, treeItemLabelStyle, TreeAlignedRow } from "./📏️row-alignment/🟦️.tsx";
export { treeFoldChevronIcon, treeCompactSiblingGapPx, treeItemSecondaryTextClassName, getTreeSiblingGapPx } from "./🎨️chrome/🟦️.tsx";
