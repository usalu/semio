// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/Table/component.tsx
/** 📊️ `Table` — the tabular data scene host: column/row/selection/sort parsing, stepper and
 * row-action-button cell renderers, row drag source wiring, row drop targets, and the per-row
 * context menu (program-supplied items merged with row-scoped button-placement actions). */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { surfaceActionArgs } from "../🗣️Interpreter/🌉️scene-host-contract/surface-action.ts";
import { restoreFocusAfterCommitV1 } from "../🎯️focus-return/🟦️.ts";
import { useCallback, useContext, useEffect, useMemo, useRef, useState } from "../⚛️react-port/🟦️.ts";
import { Button, ContextMenuController, Input, interactionMergeFromModifiers, SharedBorderRow, Table, Textarea, uiDataLabel, useLabel, useShellScopeOptional, type ContextMenuItem, type IconName, type TableColumn } from "@semio-tech/ui-react";
import { type ActionDescriptor, type ComponentSceneHostProps } from "@semio-tech/framework";
import { useWindowSurfaceMenuV1, useShellContextMenuFallback, type SurfaceContextMenuResult, useMapContextMenuSpecs } from "../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { parseSceneJsonField, WindowInstanceIdContext } from "../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { usePeerMarksV1 } from "../👥️peer-marks/🟦️.tsx";
import { createTreeRevealV1 } from "../🗣️Interpreter/🪟️tree-windows/🟦️.ts";
import { createCoalescingActionDispatcher } from "../🛠️ShellHelpers/🛑️extension-io/🟦️.ts";
// #endregion 🔌️Adapters

//#region 🔖️TableHost
//#region TableHost
//#region Types
type TableColumnRecord = { readonly id: string; readonly label: string; readonly sortable?: boolean };
type TableCellButton = { readonly iconId: IconName; readonly label?: string; readonly action: ActionDescriptor; readonly placement?: "row" | "menu" };
export type TableCellRecord =
  | { readonly kind: "text"; readonly value: string }
  | { readonly kind: "number"; readonly value: number }
  | { readonly kind: "editableText"; readonly value: string; readonly action: ActionDescriptor }
  | { readonly kind: "stepper"; readonly value: number; readonly min: number; readonly max: number; readonly step: number; readonly action: ActionDescriptor }
  | { readonly kind: "buttons"; readonly buttons: readonly TableCellButton[] };
type TableRowRecord = Record<string, unknown> & { readonly id?: string; readonly _drag?: Record<string, unknown> };

/** 📐️ How many steps one PageUp/PageDown moves a stepper cell. */
const TABLE_STEPPER_PAGE = 10;
//#endregion Types

//#region Helpers
function isTableCellRecord(value: unknown): value is TableCellRecord {
  return typeof value === "object" && value !== null && "kind" in value;
}

function dispatchCellAction(onAction: (action: ActionDescriptor) => void, descriptor: ActionDescriptor, patch: Record<string, unknown>): void {
  onAction({
    ...descriptor,
    args: { ...(typeof descriptor.args === "object" && descriptor.args != null ? descriptor.args : {}), ...patch },
  });
}

function tableRowMenuPlacementItems(row: TableRowRecord, onAction: (action: ActionDescriptor) => void): ContextMenuItem[] {
  const items: ContextMenuItem[] = [];
  for (const value of Object.values(row)) {
    if (!isTableCellRecord(value) || value.kind !== "buttons") continue;
    for (const [index, button] of value.buttons.entries()) {
      if ((button.placement ?? "row") !== "menu") continue;
      items.push({
        id: `table-row-action-${button.iconId}-${index}`,
        label: button.label === undefined ? undefined : uiDataLabel(button.label),
        icon: button.iconId,
        onSelect: () => dispatchCellAction(onAction, button.action, {}),
      });
    }
  }
  return items;
}

/** ⌨️ How far one key moves a stepper cell: arrows step once, Page keys step ten, Home/End jump to a bound. */
export function tableStepperKeyDelta(key: string, cell: { readonly value: number; readonly min: number; readonly max: number; readonly step: number }): number {
  switch (key) {
    case "ArrowUp":
    case "ArrowRight":
      return cell.step;
    case "ArrowDown":
    case "ArrowLeft":
      return -cell.step;
    case "PageUp":
      return cell.step * TABLE_STEPPER_PAGE;
    case "PageDown":
      return -cell.step * TABLE_STEPPER_PAGE;
    case "Home":
      return cell.min - cell.value;
    case "End":
      return cell.max - cell.value;
    default:
      return 0;
  }
}

/** 🧮️ The delta actually dispatched: never past `min`/`max`, and `0` when the cell already sits on that bound. */
export function tableStepperClampedDelta(delta: number, cell: { readonly value: number; readonly min: number; readonly max: number }): number {
  return Math.min(cell.max, Math.max(cell.min, cell.value + delta)) - cell.value;
}

/** ⌨️ The count a typed stepper entry commits: a finite number on the cell's step grid from its minimum up, clamped to its maximum. A negative, fractional, off-grid or non-numeric entry is refused (`undefined`), so a typo never edits the cell. */
export function tableStepperTypedValue(text: string, cell: { readonly min: number; readonly max: number; readonly step: number }): number | undefined {
  const trimmed = text.trim();
  if (!/^[+-]?\d+(\.\d+)?$/u.test(trimmed)) return undefined;
  const value = Number(trimmed);
  if (!Number.isFinite(value) || value < cell.min || !Number.isInteger((value - cell.min) / cell.step)) return undefined;
  return Math.min(cell.max, value);
}

export type TableEditableTextState = Readonly<{ base: string; draft: string; dirty: boolean; conflicted: boolean; submitted: readonly string[] }>;

/** 🔄️ Preserves a dirty cell draft and marks an external persisted change as a conflict. */
export function reconcileTableEditableText(state: TableEditableTextState, value: string): TableEditableTextState {
  const accepted = state.submitted.lastIndexOf(value);
  if (accepted >= 0) return { base: value, draft: state.dirty ? state.draft : value, dirty: state.dirty && state.draft !== value, conflicted: false, submitted: state.submitted.slice(accepted + 1) };
  if (!state.dirty || state.draft === value) return { base: value, draft: value, dirty: false, conflicted: false, submitted: state.submitted };
  return { ...state, conflicted: value !== state.base };
}

/** 📦️ Merges a committed text draft into its artifact-owned cell action. */
export function tableEditableTextAction(cell: Extract<TableCellRecord, { kind: "editableText" }>, draft: string): ActionDescriptor {
  return { ...cell.action, args: { ...(typeof cell.action.args === "object" && cell.action.args != null ? cell.action.args : {}), value: draft } };
}

/** ✏️ One locally buffered table cell; Enter or blur commits, Shift+Enter inserts a newline, Escape cancels. */
export function TableEditableTextCell({ cell, id, columnLabel, onAction }: { readonly cell: Extract<TableCellRecord, { kind: "editableText" }>; readonly id: string; readonly columnLabel: string | undefined; readonly onAction: (action: ActionDescriptor) => void }): React.ReactElement {
  const [state, setState] = useState<TableEditableTextState>(() => ({ base: cell.value, draft: cell.value, dirty: false, conflicted: false, submitted: [] }));
  const committed = useRef<string | undefined>(undefined);
  useEffect(() => setState((current) => reconcileTableEditableText(current, cell.value)), [cell.value]);
  const commit = (): void => {
    if (!state.dirty || state.conflicted || committed.current === state.draft) return;
    committed.current = state.draft;
    setState((current) => ({ ...current, submitted: [...current.submitted, state.draft] }));
    onAction(tableEditableTextAction(cell, state.draft));
  };
  const cancel = (): void => {
    setState((current) => ({ base: cell.value, draft: cell.value, dirty: false, conflicted: false, submitted: current.submitted }));
  };
  return (
    <Textarea
      aria-invalid={state.conflicted || undefined}
      aria-label={columnLabel}
      className="min-h-8 w-full min-w-0 resize-y whitespace-pre-wrap font-mono text-xs"
      data-conflict={state.conflicted ? "true" : undefined}
      data-dirty={state.dirty ? "true" : undefined}
      id={id}
      rows={1}
      value={state.draft}
      onBlur={commit}
      onFocus={() => { committed.current = undefined; }}
      onChange={(event) => {
        committed.current = undefined;
        setState((current) => ({ ...current, draft: event.target.value, dirty: event.target.value !== current.base }));
      }}
      onClick={(event) => event.stopPropagation()}
      onKeyDown={(event) => {
        event.stopPropagation();
        if (event.key === "Escape") { event.preventDefault(); cancel(); return; }
        if (event.key === "Enter" && !event.shiftKey) { event.preventDefault(); commit(); restoreFocusAfterCommitV1(document, id); }
      }}
    />
  );
}

/**
 * 🪜️ One `TableCell::Stepper` cell: decrement · value · increment, driving the SAME contract the
 * wgpu table widget drives — the cell's own `ActionDescriptor` with `{ delta }` merged into its args,
 * suppressed at the bounds. The readout carries `role="spinbutton"` with the live `aria-value*`
 * triple, so the whole control is one keyboard stop (arrows, PageUp/PageDown, Home/End). The
 * buttons keep their `button-group`/`button-group-item` slots, which is what the touch stylesheet
 * grows to `--layout-touch-min` at phone width.
 */
function TableStepperCell({ cell, id, columnLabel, onAction }: { readonly cell: Extract<TableCellRecord, { kind: "stepper" }>; readonly id: string; readonly columnLabel: string | undefined; readonly onAction: (action: ActionDescriptor) => void }): React.ReactElement {
  const decrementLabel = useLabel("ui.tableStepper.decrement");
  const incrementLabel = useLabel("ui.tableStepper.increment");
  const valueLabel = useLabel("ui.tableStepper.value");
  const readoutLabel = columnLabel?.trim() ? columnLabel : valueLabel;
  const [draft, setDraft] = useState<string | undefined>(undefined);
  useEffect(() => setDraft(undefined), [cell.value]);
  const step = (delta: number): void => {
    const clamped = tableStepperClampedDelta(delta, cell);
    if (clamped === 0) return;
    dispatchCellAction(onAction, cell.action, { delta: clamped });
  };
  const commitTyped = (): void => {
    const typed = draft === undefined ? undefined : tableStepperTypedValue(draft, cell);
    setDraft(undefined);
    if (typed !== undefined && typed !== cell.value) dispatchCellAction(onAction, cell.action, { value: typed });
  };
  return (
    <SharedBorderRow framed={false} className="h-full" data-slot="table-stepper" data-stepper-for={id} onClick={(event) => event.stopPropagation()}>
      <Button
        aria-label={`${decrementLabel} ${readoutLabel}`}
        className="shrink-0 px-2"
        data-stepper-control="decrement"
        data-stepper-for={id}
        disabled={cell.value <= cell.min}
        icon="minus"
        onClick={() => dispatchCellAction(onAction, cell.action, { delta: -cell.step })}
        tabIndex={-1}
        title={decrementLabel}
        type="button"
        variant="outline"
      />
      <Input
        aria-invalid={draft !== undefined && tableStepperTypedValue(draft, cell) === undefined ? true : undefined}
        aria-label={readoutLabel}
        aria-valuemax={cell.max}
        aria-valuemin={cell.min}
        aria-valuenow={cell.value}
        aria-valuetext={String(cell.value)}
        autoComplete="off"
        className="w-14 min-w-0 text-center font-mono text-xs"
        data-stepper-control="value"
        id={id}
        inputMode="numeric"
        onBlur={commitTyped}
        onChange={(event) => setDraft(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Enter" && draft !== undefined) {
            event.preventDefault();
            commitTyped();
            return;
          }
          if (event.key === "Escape" && draft !== undefined) {
            event.preventDefault();
            event.stopPropagation();
            setDraft(undefined);
            return;
          }
          if (draft !== undefined && (event.key === "Home" || event.key === "End")) return;
          const delta = tableStepperKeyDelta(event.key, cell);
          if (delta === 0) return;
          event.preventDefault();
          setDraft(undefined);
          step(delta);
        }}
        role="spinbutton"
        value={draft ?? String(cell.value)}
      />
      <Button
        aria-label={`${incrementLabel} ${readoutLabel}`}
        className="shrink-0 px-2"
        data-stepper-control="increment"
        data-stepper-for={id}
        disabled={cell.value >= cell.max}
        icon="plus"
        onClick={() => dispatchCellAction(onAction, cell.action, { delta: cell.step })}
        tabIndex={-1}
        title={incrementLabel}
        type="button"
        variant="outline"
      />
    </SharedBorderRow>
  );
}

function renderTableCell(cell: TableCellRecord, id: string, columnLabel: string | undefined, onAction: (action: ActionDescriptor) => void): React.ReactNode {
  switch (cell.kind) {
    case "text":
      return cell.value;
    case "number":
      return String(cell.value);
    case "editableText":
      return <SharedBorderRow framed={false} className="h-full w-full"><TableEditableTextCell cell={cell} columnLabel={columnLabel} id={id} onAction={onAction} /></SharedBorderRow>;
    case "stepper":
      return <TableStepperCell cell={cell} columnLabel={columnLabel} id={id} onAction={onAction} />;
    case "buttons":
      return (
        <SharedBorderRow framed={false} className="h-full" onClick={(event) => event.stopPropagation()}>
          {cell.buttons
            .filter((button) => (button.placement ?? "row") === "row")
            .map((button, index) => (
            <Button aria-label={button.label} icon={button.iconId} key={index} className="shrink-0 px-2" onClick={() => dispatchCellAction(onAction, button.action, {})} title={button.label} type="button" variant="outline" />
          ))}
        </SharedBorderRow>
      );
  }
}
//#endregion Helpers

/** 🐁️ The `interactionHover` wire shape of a domain-bound table row: one id and one granularity on the pointer channel, an empty list clears the domain's hover. */
export function tableHoverActionArgs(domainId: string, granularity: string, id: string | null) {
  return { domainId, channel: "pointer", targets: JSON.stringify(id === null ? [] : [{ granularity, id }]) };
}

//#region Component
export function TableHost({ node, onAction, requestContextMenu }: ComponentSceneHostProps) {
  const scene = node.table;
  const shellScope = useShellScopeOptional();
  const windowInstanceId = useContext(WindowInstanceIdContext);
  const emptySceneLabel = useLabel("ui.host.emptyScene");
  const [contextMenu, setContextMenu] = useState<(SurfaceContextMenuResult & { readonly x: number; readonly y: number }) | null>(null);
  const contextMenuTitleLabel = useLabel(contextMenu?.titleKey ?? "ui.surfaceContextMenu.row");
  const dispatch = useCallback(
    (action: string, args?: Record<string, unknown>) => {
      onAction({ controllerId: node.controllerId, action, args: surfaceActionArgs(node.surfaceId, args) });
    },
    [node.controllerId, node.surfaceId, onAction],
  );
  const mapContextMenu = useMapContextMenuSpecs(dispatch);
  const startMenu = useWindowSurfaceMenuV1(node.controllerId, node.surfaceId, !!scene && !!requestContextMenu, setContextMenu);
  const shellContextMenuFallback = useShellContextMenuFallback();
  const columns = useMemo(() => {
    if (!scene) return [] as TableColumnRecord[];
    try {
      return parseSceneJsonField<TableColumnRecord[]>(scene.columnsJson);
    } catch {
      return [];
    }
  }, [scene]);
  const rows = useMemo(() => {
    if (!scene) return [] as TableRowRecord[];
    try {
      return parseSceneJsonField<TableRowRecord[]>(scene.rowsJson);
    } catch {
      return [];
    }
  }, [scene]);
  const rowIds = useMemo(() => new Map(rows.map((row, index) => [row, String(row.id ?? row.pluginId ?? index)])), [rows]);
  const getRowId = useCallback((row: TableRowRecord): string => {
    const id = rowIds.get(row);
    if (id === undefined) throw new Error("table row is not part of the captured scene");
    return id;
  }, [rowIds]);
  const selectedRows = useMemo(() => {
    if (!scene?.selectionJson) return undefined;
    try {
      const parsed = parseSceneJsonField<{ readonly selectedIds?: readonly string[] }>(scene.selectionJson);
      return new Set(parsed.selectedIds ?? []);
    } catch {
      return undefined;
    }
  }, [scene]);
  const sort = useMemo(() => {
    if (!scene?.sortJson) return undefined;
    try {
      return parseSceneJsonField<{ readonly columnId?: string; readonly direction?: "asc" | "desc" }>(scene.sortJson);
    } catch {
      return undefined;
    }
  }, [scene]);
  const tableColumns = useMemo<TableColumn<TableRowRecord>[]>(
    () =>
      columns.map((column) => ({
        id: column.id,
        header: column.label,
        sortable: column.sortable,
        accessor: (row) => {
          const value = row[column.id];
          if (isTableCellRecord(value)) return renderTableCell(value, `${node.surfaceId}.${getRowId(row)}.${column.id}`, column.label, onAction);
          return String(value ?? "");
        },
      })),
    [columns, getRowId, node.surfaceId, onAction],
  );

  const peerMarks = usePeerMarksV1(scene?.domainId, shellScope?.i18n.language);
  const hoverDomainId = scene?.domainId;
  const hoverGranularityId = scene?.domainGranularityId;
  const hoverWindowId = windowInstanceId ?? node.surfaceId;
  const publishedHoverRef = useRef<string | null>(null);
  const publishHover = useMemo(() => hoverDomainId && hoverGranularityId
    ? createCoalescingActionDispatcher<string | null>((id) => {
      publishedHoverRef.current = id;
      return onAction({ controllerId: node.controllerId, action: "interactionHover", args: { surfaceId: node.surfaceId, windowId: hoverWindowId, ...tableHoverActionArgs(hoverDomainId, hoverGranularityId, id) } });
    })
    : undefined, [hoverDomainId, hoverGranularityId, hoverWindowId, node.controllerId, node.surfaceId, onAction]);
  useEffect(() => () => { if (publishedHoverRef.current !== null) publishHover?.(null); }, [publishHover]);

  const hostRef = useRef<HTMLDivElement | null>(null);
  const revealRef = useRef<ReturnType<typeof createTreeRevealV1> | null>(null);
  const reveal = revealRef.current ??= createTreeRevealV1();
  useEffect(() => {
    reveal.selected(selectedRows ? [...selectedRows] : null);
    if (hostRef.current) reveal.reveal(hostRef.current);
  }, [reveal, selectedRows, rows]);

  if (!scene) return <div className="semio-table-empty">{emptySceneLabel}</div>;

  const rowDragMime = scene.rowDragMime;
  const dropAction = scene.dropActionJson ? parseSceneJsonField<ActionDescriptor>(scene.dropActionJson) : undefined;

  return (
    <div
      ref={hostRef}
      onWheelCapture={() => reveal.cancel()}
      onPointerDownCapture={() => reveal.cancel()}
      onKeyDownCapture={() => reveal.cancel()}
      className="semio-table-host h-full min-h-0 w-full"
      data-surface-id={node.surfaceId}
      onDragOver={
        dropAction
          ? (event) => {
              event.preventDefault();
              event.dataTransfer.dropEffect = "copy";
            }
          : undefined
      }
      onDrop={
        dropAction
          ? (event) => {
              event.preventDefault();
              const encoded = [...event.dataTransfer.types].filter((kind) => kind.startsWith("application/x-semio-")).map((kind) => event.dataTransfer.getData(kind))[0];
              if (!encoded?.trim()) return;
              try {
                dispatchCellAction(onAction, dropAction, JSON.parse(encoded) as Record<string, unknown>);
              } catch {
                return;
              }
            }
          : undefined
      }
    >
      <Table
        className="h-full w-full"
        columns={tableColumns}
        data={rows}
        getRowId={getRowId}
        selectedRows={selectedRows}
        rowPeerMarks={peerMarks}
        sortColumn={sort?.columnId}
        sortDirection={sort?.direction}
        onSort={(columnId, direction) =>
          onAction({
            controllerId: node.controllerId,
            action: "sortTable",
            args: { surfaceId: node.surfaceId, columnId, direction },
          })
        }
        rowDragProps={
          rowDragMime
            ? (row) =>
                row._drag
                  ? {
                      draggable: true,
                      onDragStart: (event) => {
                        event.dataTransfer.setData(rowDragMime, JSON.stringify(row._drag));
                        event.dataTransfer.effectAllowed = "copy";
                      },
                    }
                  : {}
            : undefined
        }
        onRowMouseEnter={publishHover ? (row) => publishHover(getRowId(row)) : undefined}
        onRowMouseLeave={publishHover ? () => publishHover(null) : undefined}
        onRowClick={(row, _index, event) =>
          scene.domainId && scene.domainGranularityId
            ? onAction({
                controllerId: node.controllerId,
                action: "interactionSelect",
                args: { domainId: scene.domainId, targets: JSON.stringify([{ granularity: scene.domainGranularityId, id: getRowId(row) }]), merge: interactionMergeFromModifiers(event), method: "pick" },
              })
            : onAction({
                controllerId: node.controllerId,
                action: "selectRow",
                args: { surfaceId: node.surfaceId, row },
              })
        }
        onRowContextMenu={(row, index, event) => {
          if (!requestContextMenu) return;
          event.preventDefault();
          event.stopPropagation();
          const rowId = String(row.id ?? row.pluginId ?? index);
          void startMenu(event.currentTarget, async (openMenu, _current, bind) => {
            const menu = await openMenu(
              requestContextMenu,
              {
                menu: { id: "table", args: null },
                surface: {
                  surfaceId: node.surfaceId,
                  kind: "table",
                  hits: [{ domain: "row", id: rowId }],
                  selection: selectedRows && selectedRows.size > 0 ? [{ domain: "row", ids: [...selectedRows] }] : [],
                },
                point: { x: event.clientX, y: event.clientY },
              },
              mapContextMenu,
              shellContextMenuFallback,
            );
            if (!menu) return;
            const menuActions = bind(tableRowMenuPlacementItems(row, onAction));
            setContextMenu({
              x: event.clientX,
              y: event.clientY,
              ...menu,
              items: menuActions.length ? [...menu.items, ...(menu.items.length ? [{ id: "table-row-action-separator", separator: true } as ContextMenuItem] : []), ...menuActions] : menu.items,
            });
          });
        }}
      />
      <ContextMenuController
        title={contextMenuTitleLabel}
        open={contextMenu != null}
        position={contextMenu ?? { x: 0, y: 0 }}
        items={contextMenu?.items ?? []}
        onOpenChange={(open) => {
          if (!open) setContextMenu(null);
        }}
      />
    </div>
  );
}
//#endregion Component
//#endregion TableHost
//#endregion 🔖️TableHost
