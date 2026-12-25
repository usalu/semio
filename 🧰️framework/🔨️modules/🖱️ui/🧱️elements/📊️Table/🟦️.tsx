// #region 🧲️Header
// 💻️ framework/ui/elements/📊️Table/component.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// 2026 Kinan Sarakbi <kinan.sarak@gmail.com>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
// #endregion 🧲️Header

// #region 🔌️Adapters
import * as React from "react";
import { closestCenter, DndContext, PointerSensor, useDraggable, useDroppable, useSensor, useSensors } from "@dnd-kit/core";
import { type UiLabel } from "../🎗️UiLabel/🟦️.tsx";
import { reactHostPort } from "../🔌️Ports/⚛️react/🟦️.ts";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { Scrollable } from "../📜️Scrollable/🟦️.tsx";
import { surfaceClass } from "../../🔨️modules/🌈️surface-presentation/🟦️.ts";
import { useLabel } from "../🏷️Label/🟦️.tsx";
import { interactiveActiveFillClass, interactiveControlTransitionClass, interactiveHoverClass } from "../../🔨️modules/🖱️interaction-presentation/🟦️.ts";
import { useUiDriverDragSurface, useNativeDragArm } from "../🚗️UiDriver/🟦️.tsx";
import { useSharedBorderFrameRef } from "../🗂️WindowChrome/shared-border.ts";
import { DragHandle } from "../🧱️DragHandle/🟦️.tsx";
import { beginNativeDragGhost, dragLabelOf, dragSourceAttributes, dropPlaceAttributes, useDndGhost } from "../../🔨️modules/🫳️pointer-drag/🟦️.tsx";
import { ContextMenuTriggerButton } from "../🖱️ContextMenu/🔘️trigger/🟦️.tsx";
// #endregion 🔌️Adapters

// #region 🛎️Table
// Sortable, hierarchical data table with drag-drop support.
// Consumers MUST provide columns and data arrays.

/** 📊️ Private interactive table-row presentation. */
const tableRowInteractiveClass = cn("text-element", interactiveControlTransitionClass, interactiveHoverClass);

/** 🔲️ Each table band owns its bottom seam and can share it with the state outline of the next row. */
const tableBandBorder = { "data-shared-border-frame": "", "data-shared-border-edges": "bottom", "data-shared-border-delegate": "self" } as const;

/** 📏️ The compositor paints the seam on the last pixel row of a band cell; half a hairline above and below keeps the cell content where the collapsed native border left it. */
const tableSeamPadClass = "py-[calc(var(--stroke-hairline)/2)]";

/** ☑️ Private selected table-row presentation. */
const tableRowSelectedClass = interactiveActiveFillClass;

/**
 * 🔢️ Union type for ascending or descending sort order.
 **/
export type SortDirection = "asc" | "desc";

/** 🔀️ The direction a header click requests: an unsorted or descending column sorts ascending, an ascending one flips to descending. */
export function tableSortNextDirectionV1(columnId: string, sortColumn: string | undefined, sortDirection: SortDirection | undefined): SortDirection {
  return sortColumn === columnId && sortDirection === "asc" ? "desc" : "asc";
}

/** ⌨️ Whether a key press activates a focused row: Enter or Space pressed on the row itself, never on a control inside one of its cells (those keep their own keys). A row is a table row, not a button, so the row's own menu trigger is never a nested interactive control. */
export function rowActivationKeyV1(key: string, onRow: boolean): boolean {
  return onRow && (key === "Enter" || key === " ");
}

/** ♿️ The `aria-sort` a header announces for the table's active sort. */
export function tableSortAriaV1(columnId: string, sortColumn: string | undefined, sortDirection: SortDirection | undefined): "ascending" | "descending" | undefined {
  if (sortColumn !== columnId) return undefined;
  return sortDirection === "desc" ? "descending" : "ascending";
}

/** 👥️ One peer's mark on a table row: whose it is, whether it is a selection or a hover, the CSS colour of the peer and the localized sentence a screen reader speaks. */
export interface TablePeerMark {
  readonly actor: string;
  readonly label: string;
  readonly kind: "selection" | "hover";
  readonly color: string;
  readonly description: string;
}

/** 👥️ The row attributes that carry peer marks: a distinct inset bar per mark (width, hover style and colour read from the `--peer-mark-*` theme variables), the marks as data attributes and their descriptions as the row's `aria-description`; nothing for an unmarked row. */
export function tablePeerMarkRowPropsV1(marks: readonly TablePeerMark[] | undefined): Record<string, unknown> {
  if (marks === undefined || marks.length === 0) return {};
  return {
    "data-peer-marks": marks.map((mark) => `${mark.kind}:${mark.actor}`).join(" "),
    "aria-description": marks.map((mark) => mark.description).join(", "),
    style: { boxShadow: marks.map((mark, index) => `inset calc(var(--peer-mark-width, 1) * ${(index + 1) * 3}px) 0 0 0 ${mark.color}`).join(", ") },
  };
}

/** 👥️ The visible peer badges of a row (initials in the peer colour, dashed outline for a hover); hidden from assistive tech because the row itself speaks the marks. */
function TablePeerBadges({ marks }: { readonly marks: readonly TablePeerMark[] | undefined }) {
  if (marks === undefined || marks.length === 0) return null;
  return (
    <span aria-hidden="true" data-slot="table-peer-badges" className="pointer-events-none flex shrink-0 items-center gap-px">
      {marks.map((mark) => (
        <span key={`${mark.kind}:${mark.actor}`} data-peer-badge={mark.kind} data-peer-actor={mark.actor} className="rounded-sm px-1 text-[0.625rem] leading-4 text-white" style={{ background: mark.color, outline: mark.kind === "hover" ? "1px dashed currentColor" : undefined, opacity: mark.kind === "hover" ? "var(--peer-mark-hover-opacity, 0.7)" : 1 }}>
          {mark.label.slice(0, 2).toUpperCase()}
        </span>
      ))}
    </span>
  );
}

/**
 * 🗺️ Configuration interface for a table column definition.
 **/
export interface TableColumn<T = unknown> {
  id: string;
  header: React.ReactNode;
  accessor: (row: T) => React.ReactNode;
  width?: string;
  className?: string;
  headerClassName?: string;
  /** 🧱️ `row`: the cell hosts a shared border row that fills it edge to edge, so the cell draws no padding or gap of its own. */
  cell?: "row";
  sortable?: boolean;
  visible?: boolean | ((data: T[]) => boolean);
}

/**
 * 🌳️ Interface for hierarchical row data with parent/child relations.
 **/
export interface HierarchicalRowData {
  readonly id: string;
  readonly level?: number;
  readonly parentId?: string | null;
  readonly hasChildren?: boolean;
  readonly isExpanded?: boolean;
}

/**
 * ➡️ Configuration interface for table drag-and-drop behavior.
 **/
export interface DragDropConfig {
  enabled?: boolean;
  /** ⏱️ Delay (ms) before pointer drag activates so double-click can reach the row. */
  pointerActivationDelayMs?: number;
  /** ↔ Pointer movement tolerance (px) while waiting for {@link DragDropConfig.pointerActivationDelayMs}. */
  pointerActivationTolerancePx?: number;
  /** 📏️ Immediate drag after pointer movement (px); ignored when {@link DragDropConfig.pointerActivationDelayMs} is set. */
  pointerActivationDistancePx?: number;
  onDragStart?: (rowId: string) => void;
  onDragEnd?: (event: { active: string; over: string | null }) => void;
  canDrag?: (rowId: string) => boolean;
  canDrop?: (draggedId: string, targetId: string) => boolean;
}

/**
 * 📇️ Props interface for the Table component.
 **/
export interface TableProps<T = unknown> {
  columns: TableColumn<T>[];
  data: T[];
  onRowClick?: (row: T, index: number, event: React.MouseEvent) => void;
  onRowContextMenu?: (row: T, index: number, event: React.MouseEvent) => void;
  onRowDoubleClick?: (row: T, index: number) => void;
  onRowMouseEnter?: (row: T, index: number) => void;
  onRowMouseLeave?: (row: T, index: number) => void;
  rowClassName?: (row: T, index: number) => string;
  rowKey?: (row: T, index: number) => string;
  emptyMessage?: UiLabel;
  className?: string;
  sortColumn?: string;
  sortDirection?: SortDirection;
  onSort?: (columnId: string, direction: SortDirection) => void;
  selectedRows?: Set<string> | string[];
  getRowId?: (row: T) => string;
  stickyHeader?: boolean;
  headerClassName?: string;
  rowHeight?: "compact" | "normal" | "comfortable";
  focusedItemId?: string;
  onFocusComplete?: () => void;
  renderMobileRow?: (row: T, index: number, isSelected: boolean, onClick: (e: React.MouseEvent) => void, onDoubleClick: () => void) => React.ReactNode;
  isMobile?: boolean;
  hierarchical?: boolean;
  onToggleRow?: (rowId: string) => void;
  renderDocumentControls?: (row: T & HierarchicalRowData) => React.ReactNode;
  dragDrop?: DragDropConfig;
  /** 🧲️ Native (cross-window) HTML5 drag attributes for a row — for `declarativeTreeDragController`-style dataTransfer drags; independent of {@link TableProps.dragDrop}'s dnd-kit reordering. */
  rowDragProps?: (row: T, index: number) => React.HTMLAttributes<HTMLTableRowElement>;
  wrapperComponent?: React.ComponentType<{ children: React.ReactNode }>;
  /** 👥️ The peers' marks on one row, from the presence roster; unmarked rows return nothing. */
  rowPeerMarks?: (rowId: string) => readonly TablePeerMark[];
}

interface TableDraggableRowProps<T> {
  peerMarks?: readonly TablePeerMark[];
  row: T;
  rowId: string;
  index: number;
  isSelected: boolean;
  customRowClassName: string;
  activeId: string | null;
  rowHeightClass: string;
  visibleColumns: TableColumn<T>[];
  dragDrop?: DragDropConfig;
  onRowClick?: (row: T, index: number, event: React.MouseEvent) => void;
  onRowContextMenu?: (row: T, index: number, event: React.MouseEvent) => void;
  onRowDoubleClick?: (row: T, index: number) => void;
  onRowMouseEnter?: (row: T, index: number) => void;
  onRowMouseLeave?: (row: T, index: number) => void;
}

/** 🖱 Native HTML5 table-row drag that honors the UI driver (handle vs surface). */
function TableHtml5DragRow<T>({
  peerMarks,
  row,
  rowId,
  index,
  isSelected,
  customRowClassName,
  isDragging,
  rowHeightClass,
  visibleColumns,
  rowDragProps,
  onRowClick,
  onRowContextMenu,
  onRowDoubleClick,
  onRowMouseEnter,
  onRowMouseLeave,
}: {
  readonly peerMarks?: readonly TablePeerMark[];
  readonly row: T;
  readonly rowId: string;
  readonly index: number;
  readonly isSelected: boolean;
  readonly customRowClassName: string;
  readonly isDragging: boolean;
  readonly rowHeightClass: string;
  readonly visibleColumns: TableColumn<T>[];
  readonly rowDragProps?: (row: T, index: number) => React.HTMLAttributes<HTMLTableRowElement>;
  readonly onRowClick?: (row: T, index: number, event: React.MouseEvent) => void;
  readonly onRowContextMenu?: (row: T, index: number, event: React.MouseEvent) => void;
  readonly onRowDoubleClick?: (row: T, index: number) => void;
  readonly onRowMouseEnter?: (row: T, index: number) => void;
  readonly onRowMouseLeave?: (row: T, index: number) => void;
}) {
  const driverSurfaceDrag = useUiDriverDragSurface();
  const { armed, arm } = useNativeDragArm();
  const dragProps = rowDragProps?.(row, index) ?? {};
  const wantsDrag = Boolean(dragProps.draggable || dragProps.onDragStart);
  const effectiveDraggable = wantsDrag && (driverSurfaceDrag || armed);
  const baseRowClassName = cn(
    rowHeightClass,
    tableRowInteractiveClass,
    isSelected && tableRowSelectedClass,
    wantsDrag && driverSurfaceDrag && "cursor-grab active:cursor-grabbing",
    onRowClick && "cursor-selectable",
    customRowClassName,
  );
  const { draggable: _ignoredDraggable, className: dragClassName, ...restDragProps } = dragProps;
  return (
    <tr
      className={cn(baseRowClassName, dragClassName)}
      draggable={effectiveDraggable || undefined}
      {...tableBandBorder}
      data-shared-border-interactive={onRowClick ? "" : undefined}
      data-active={isSelected ? "true" : undefined}
      {...tablePeerMarkRowPropsV1(peerMarks)}
      {...dragSourceAttributes(isDragging)}
      {...restDragProps}
      onDragStart={(event) => {
        if (wantsDrag) beginNativeDragGhost(event, dragLabelOf(event.currentTarget));
        restDragProps.onDragStart?.(event);
      }}
      onClick={(e) => {
        if (e.detail >= 2) {
          onRowDoubleClick?.(row, index);
          return;
        }
        onRowClick?.(row, index, e);
      }}
      onContextMenu={(e) => {
        onRowContextMenu?.(row, index, e);
      }}
      onMouseEnter={() => onRowMouseEnter?.(row, index)}
      onMouseLeave={() => onRowMouseLeave?.(row, index)}
      tabIndex={onRowClick ? 0 : undefined}
      onKeyDown={onRowClick ? (event) => { if (rowActivationKeyV1(event.key, event.target === event.currentTarget)) { event.preventDefault(); onRowClick(row, index, event as unknown as React.MouseEvent<HTMLTableRowElement>); } } : undefined}
      data-row-id={rowId}
    >
      {visibleColumns.map((column, columnIndex) => (
        <td key={column.id} className={`${rowHeightClass} ${column.cell === "row" ? "p-0" : "px-single"} ${tableSeamPadClass} align-middle text-sm [&_svg:not([class*='size-'])]:size-small [&_img]:size-small ${column.className || ""}`}>
          <div className={column.cell === "row" ? "flex h-full min-w-0 items-stretch" : "flex items-center h-full min-w-0 gap-1"}>
            {wantsDrag && !driverSurfaceDrag && columnIndex === 0 ? (
              <DragHandle labelId="ui.tree.drag.transfer" iconKind="move" onPointerDown={arm} onClick={(event) => event.stopPropagation()} />
            ) : null}
            {columnIndex === 0 ? <TablePeerBadges marks={peerMarks} /> : null}
            {column.accessor(row)}
            {onRowContextMenu !== undefined && columnIndex === visibleColumns.length - 1 ? <ContextMenuTriggerButton className="ml-auto" resolveTarget={(button) => button.closest("tr")} /> : null}
          </div>
        </td>
      ))}
    </tr>
  );
}

function TableDraggableRow<T>({ peerMarks, row, rowId, index, isSelected, customRowClassName, activeId, rowHeightClass, visibleColumns, dragDrop, onRowClick, onRowContextMenu, onRowDoubleClick, onRowMouseEnter, onRowMouseLeave }: TableDraggableRowProps<T>) {
  const driverSurfaceDrag = useUiDriverDragSurface();
  const canDragRow = !dragDrop?.canDrag || dragDrop.canDrag(rowId);
  const {
    attributes,
    listeners,
    setNodeRef: setDraggableRef,
    isDragging: isDraggingHook,
  } = useDraggable({
    id: rowId,
    disabled: !canDragRow,
    data: { row },
  });
  const { setNodeRef: setDroppableRef, isOver } = useDroppable({
    id: rowId,
    data: { row },
  });
  const combinedRef = (node: HTMLElement | null) => {
    setDraggableRef(node);
    setDroppableRef(node);
  };
  const baseRowClassName = cn(rowHeightClass, tableRowInteractiveClass, isSelected && tableRowSelectedClass);
  const isDragging = activeId === rowId || isDraggingHook;
  const dropPlace = activeId !== null && !isDragging && (dragDrop?.canDrop?.(activeId, rowId) ?? true) ? (isOver ? "active" : "available") : undefined;
  return (
    <tr
      ref={combinedRef}
      {...dragSourceAttributes(isDragging)}
      {...dropPlaceAttributes(dropPlace)}
      className={`${baseRowClassName} ${customRowClassName} ${onRowClick ? "cursor-selectable" : ""}`}
      {...tableBandBorder}
      data-shared-border-interactive={onRowClick ? "" : undefined}
      data-active={isSelected ? "true" : undefined}
      {...tablePeerMarkRowPropsV1(peerMarks)}
      {...(canDragRow && driverSurfaceDrag ? { ...attributes, ...listeners } : canDragRow ? { ...attributes } : {})}
      onClick={(e) => {
        if (e.detail >= 2) {
          onRowDoubleClick?.(row, index);
          return;
        }
        onRowClick?.(row, index, e);
      }}
      onContextMenu={(e) => {
        onRowContextMenu?.(row, index, e);
      }}
      onMouseEnter={() => onRowMouseEnter?.(row, index)}
      onMouseLeave={() => onRowMouseLeave?.(row, index)}
      tabIndex={onRowClick ? 0 : undefined}
      onKeyDown={onRowClick ? (event) => { if (rowActivationKeyV1(event.key, event.target === event.currentTarget)) { event.preventDefault(); onRowClick(row, index, event as unknown as React.MouseEvent<HTMLTableRowElement>); } } : undefined}
      data-row-id={rowId}
    >
      {visibleColumns.map((column, columnIndex) => (
        <td key={column.id} className={`${rowHeightClass} ${column.cell === "row" ? "p-0" : "px-single"} ${tableSeamPadClass} align-middle text-sm [&_svg:not([class*='size-'])]:size-small [&_img]:size-small ${column.className || ""}`}>
          <div className={column.cell === "row" ? "flex h-full min-w-0 items-stretch" : "flex items-center h-full min-w-0 gap-1"}>
            {canDragRow && !driverSurfaceDrag && columnIndex === 0 ? (
              <DragHandle labelId="ui.tree.drag.sort" attributes={attributes} listeners={listeners} onClick={(event) => event.stopPropagation()} />
            ) : null}
            {columnIndex === 0 ? <TablePeerBadges marks={peerMarks} /> : null}
            {column.accessor(row)}
            {onRowContextMenu !== undefined && columnIndex === visibleColumns.length - 1 ? <ContextMenuTriggerButton className="ml-auto" resolveTarget={(button) => button.closest("tr")} /> : null}
          </div>
        </td>
      ))}
    </tr>
  );
}

/**
 * 🗂️ Table holds the data fields for a Table record.
 **/
const Table = <T,>({
  columns,
  data,
  onRowClick,
  onRowContextMenu,
  onRowDoubleClick,
  onRowMouseEnter,
  onRowMouseLeave,
  rowClassName,
  rowKey,
  emptyMessage,
  className = "",
  sortColumn,
  sortDirection,
  onSort,
  selectedRows,
  getRowId,
  stickyHeader = true,
  headerClassName = "",
  rowHeight = "normal",
  focusedItemId,
  onFocusComplete,
  renderMobileRow,
  isMobile = false,
  hierarchical = false,
  onToggleRow,
  renderDocumentControls,
  dragDrop,
  rowDragProps,
  wrapperComponent: WrapperComponent,
  rowPeerMarks,
}: TableProps<T>) => {
  const noDataLabel = useLabel("ui.common.noData");
  const resolvedEmptyMessage = emptyMessage ?? noDataLabel;
  const selectedSet = selectedRows instanceof Set ? selectedRows : new Set(selectedRows || []);
  const scrollAreaRef = reactHostPort.useRef<HTMLDivElement>(null);
  const headerRef = useSharedBorderFrameRef<HTMLTableSectionElement>();
  const [activeId, setActiveId] = reactHostPort.useState<string | null>(null);
  const dragGhost = useDndGhost((rowId) => dragLabelOf(document.querySelector(`[data-row-id=${JSON.stringify(rowId)}]`)));

  const sensors = useSensors(
    useSensor(PointerSensor, {
      activationConstraint:
        dragDrop?.pointerActivationDelayMs != null
          ? {
              delay: dragDrop.pointerActivationDelayMs,
              tolerance: dragDrop.pointerActivationTolerancePx ?? 5,
            }
          : {
              distance: dragDrop?.pointerActivationDistancePx ?? 8,
            },
    }),
  );

  reactHostPort.useEffect(() => {
    if (focusedItemId && scrollAreaRef.current) {
      const rowElements = scrollAreaRef.current.querySelectorAll(isMobile ? "[data-row]" : "tbody tr");
      let focusedIndex = -1;

      data.forEach((row, index) => {
        const rowId = getRowId ? getRowId(row) : rowKey ? rowKey(row, index) : index.toString();
        if (rowId === focusedItemId) {
          focusedIndex = index;
        }
      });

      const focusedRow=focusedIndex>=0?rowElements[focusedIndex]:undefined;
      if (focusedRow) {
        focusedRow.scrollIntoView({ behavior: "smooth", block: "center" });
        if (onFocusComplete) {
          setTimeout(() => onFocusComplete(), 600);
        }
      }
    }
  }, [focusedItemId, data, getRowId, rowKey, onFocusComplete, isMobile]);

  const rowHeightClass = {
    compact: "h-small",
    normal: "h-medium",
    comfortable: "h-large",
  }[rowHeight];

  const visibleColumns = columns.filter((col) => {
    if (col.visible === undefined) return true;
    if (typeof col.visible === "boolean") return col.visible;
    return col.visible(data);
  });

  const handleDragStart = (event: any) => {
    const id = event.active.id;
    setActiveId(id);
    dragGhost.start(event);
    dragDrop?.onDragStart?.(id);
  };

  const handleDragEnd = (event: any) => {
    const { active, over } = event;
    setActiveId(null);
    dragGhost.end();
    if (dragDrop?.onDragEnd) {
      dragDrop.onDragEnd({ active: active.id, over: over?.id || null });
    }
  };

  const renderTableContent = () => {
    if (isMobile && renderMobileRow) {
      return (
        <Scrollable ref={scrollAreaRef} className={`h-full w-full ${className}`}>
          <div className="flex flex-col">
            {data.length === 0 ? (
              <div className="p-small text-center text-muted-foreground">{resolvedEmptyMessage}</div>
            ) : (
              data.map((row, index) => {
                const key = rowKey ? rowKey(row, index) : index.toString();
                const rowId = getRowId ? getRowId(row) : key;
                const isSelected = selectedSet.has(rowId);
                return (
                  <div key={key} data-row onMouseEnter={() => onRowMouseEnter?.(row, index)} onMouseLeave={() => onRowMouseLeave?.(row, index)}>
                    {renderMobileRow(
                      row,
                      index,
                      isSelected,
                      (e) => onRowClick?.(row, index, e),
                      () => onRowDoubleClick?.(row, index),
                    )}
                  </div>
                );
              })
            )}
          </div>
        </Scrollable>
      );
    }

    return (
      <Scrollable ref={scrollAreaRef} orientation="both" className={`h-full w-full ${className}`}>
        <table className="w-full border-collapse">
          <thead ref={headerRef} {...tableBandBorder} className={cn(surfaceClass, stickyHeader && "sticky top-0 z-panel", headerClassName)}>
            <tr className="h-large">
              {visibleColumns.map((column) => (
                <th
                  key={column.id}
                  aria-sort={tableSortAriaV1(column.id, sortColumn, sortDirection)}
                  className={`text-start p-single pb-[calc(var(--spacing-single)+var(--stroke-hairline)/2)] font-medium h-large text-element ${column.headerClassName || column.className || ""}`}
                  style={{ width: column.width }}
                >
                  {column.sortable && onSort ? (
                    <button type="button" className={cn("inline-flex items-center gap-1 font-medium", interactiveControlTransitionClass, interactiveHoverClass)} onClick={() => onSort(column.id, tableSortNextDirectionV1(column.id, sortColumn, sortDirection))}>
                      {column.header}
                      {sortColumn === column.id ? <span aria-hidden="true">{sortDirection === "desc" ? "↓" : "↑"}</span> : null}
                    </button>
                  ) : (
                    column.header
                  )}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {data.length === 0 ? (
              <tr>
                <td colSpan={visibleColumns.length} className="p-small text-center text-muted-foreground">
                  {resolvedEmptyMessage}
                </td>
              </tr>
            ) : (
              data.map((row, index) => {
                const key = rowKey ? rowKey(row, index) : index.toString();
                const rowId = getRowId ? getRowId(row) : key;
                const isSelected = selectedSet.has(rowId);
                const customRowClassName = rowClassName ? rowClassName(row, index) : "";

                if (dragDrop?.enabled) {
                  return (
                    <TableDraggableRow
                      key={key}
                      row={row}
                      rowId={rowId}
                      index={index}
                      isSelected={isSelected}
                      customRowClassName={customRowClassName}
                      peerMarks={rowPeerMarks?.(rowId)}
                      activeId={activeId}
                      rowHeightClass={rowHeightClass}
                      visibleColumns={visibleColumns}
                      dragDrop={dragDrop}
                      onRowClick={onRowClick}
                      onRowContextMenu={onRowContextMenu}
                      onRowDoubleClick={onRowDoubleClick}
                      onRowMouseEnter={onRowMouseEnter}
                      onRowMouseLeave={onRowMouseLeave}
                    />
                  );
                }

                const isDragging = activeId === rowId;

                return (
                  <TableHtml5DragRow
                    key={key}
                    row={row}
                    rowId={rowId}
                    index={index}
                    isSelected={isSelected}
                    customRowClassName={customRowClassName}
                    peerMarks={rowPeerMarks?.(rowId)}
                    isDragging={isDragging}
                    rowHeightClass={rowHeightClass}
                    visibleColumns={visibleColumns}
                    rowDragProps={rowDragProps}
                    onRowClick={onRowClick}
                    onRowContextMenu={onRowContextMenu}
                    onRowDoubleClick={onRowDoubleClick}
                    onRowMouseEnter={onRowMouseEnter}
                    onRowMouseLeave={onRowMouseLeave}
                  />
                );
              })
            )}
          </tbody>
        </table>
      </Scrollable>
    );
  };

  const content = renderTableContent();

  if (dragDrop?.enabled) {
    return (
      <DndContext sensors={sensors} collisionDetection={closestCenter} onDragStart={handleDragStart} onDragMove={dragGhost.move} onDragCancel={() => { setActiveId(null); dragGhost.end(); }} onDragEnd={handleDragEnd}>
        {WrapperComponent ? <WrapperComponent>{content}</WrapperComponent> : content}
        {dragGhost.ghost}
      </DndContext>
    );
  }

  return WrapperComponent ? <WrapperComponent>{content}</WrapperComponent> : content;
};

export { Table };

/**
 * 🗄️ Props interface for the TableSkeleton component.
 **/
export interface TableSkeletonProps {
  columns: TableColumn[];
  rowCount?: number;
  className?: string;
}

/**
 * 🧮️ Skeleton loading placeholder for a table.
 **/
export const TableSkeleton: React.FC<TableSkeletonProps> = ({ columns, rowCount = 5, className = "" }) => (
  <Scrollable className={`h-full w-full ${className}`}>
    <table className="w-full border-collapse">
      <thead {...tableBandBorder} className={cn(surfaceClass, "sticky top-0 z-panel")}>
        <tr className="h-large">
          {columns.map((column) => (
            <th key={column.id} className={`text-start p-single pb-[calc(var(--spacing-single)+var(--stroke-hairline)/2)] text-sm font-medium h-large ${column.className || ""}`} style={{ width: column.width }}>
              {column.header}
            </th>
          ))}
        </tr>
      </thead>
      <tbody>
        {Array.from({ length: rowCount }).map((_, index) => (
          <tr key={index} {...tableBandBorder} className="h-medium">
            {columns.map((column) => (
              <td key={column.id} className={`h-medium px-single ${tableSeamPadClass} align-middle text-sm [&_svg:not([class*='size-'])]:size-small [&_img]:size-small ${column.className || ""}`}>
                <div className="flex items-center h-full min-w-0">
                  <div className="h-small bg-muted-foreground/20 motion-safe:animate-pulse w-full" />
                </div>
              </td>
            ))}
          </tr>
        ))}
      </tbody>
    </table>
  </Scrollable>
);

// #endregion 🛎️Table
