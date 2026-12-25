// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/🧩️BlockListHost/component.tsx
/** 🧱️ `🧩️BlockListHost` — the step/block-list scene host: a windowed, keyboard-operable nested list with
 * multi-selection, inline renaming, pointer dragging, a block palette and the host events of `block-list@1`. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import * as React from "../⚛️react-port/🟦️.ts";
import { useCallback, useContext, useEffect, useId, useLayoutEffect, useMemo, useRef, useState, type KeyboardEvent, type MouseEvent, type PointerEvent as ReactPointerEvent } from "../⚛️react-port/🟦️.ts";
import { blockListPaletteTargetStepIdV1, type BlockListBlock, type BlockListCommand, type BlockListPaletteEntry, type BlockListStep, type ActionDescriptor, type ComponentSceneHostProps } from "@semio-tech/framework";
import {
  Button,
  cn,
  ContextMenuController,
  DragHandle,
  Icon,
  SharedBorderRow,
  SharedBorderRowCell,
  useLabel,
  useNativeDragArm,
  useUiDriverDragSurface,
  type ContextMenuItem,
  type IconName,
  type UiTranslationKey,
  sharedBorderlessBoxProps } from "@semio-tech/ui-react";
import { openSurfaceContextMenu, useShellContextMenuFallback, useMapContextMenuSpecs } from "../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { WindowInstanceIdContext } from "../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { blockListCountV1, blockListKeyIntentV1, blockListMoveEventsV1, blockListMoveTargetV1, blockListNamesStepV1, blockListStepKeyV1, blockListStepSelectedV1, blockListOrderV1, blockListPickV1, blockListPositionsV1, blockListSpaceV1, blockListWindowV1, type BlockListIntentV1, type BlockListEventV1, type BlockListPlaceV1 } from "./🧭️model/🟦️.ts";
import { blockListInsertionAtV1, useBlockListDragV1, type BlockListDragSubjectV1, type BlockListInsertionV1 } from "./🖐️drag/🟦️.ts";
import { BlockPreview, blockListPreviewHeightV1 } from "./🖼️preview/🟦️.tsx";
// #endregion 🔌️Adapters

//#region 🔖️BlockListHost
//#region Types
const PALETTE_DRAG_MIME = "application/x-semio-block-list-block-kind";
const VIEWPORT_FALLBACK = 800;
const OVERSCAN = 6;
const UNSEEN_ROW_EXTENT = 64;
const REQUEST_MARGIN = 10;
const EMPTY_STEP_HEIGHT = 32;
const TOUCH_TARGET = "[@media(pointer:coarse)]:min-h-11 [@media(pointer:coarse)]:min-w-11";

type Row =
  | { readonly key: string; readonly kind: "step"; readonly at: number; readonly step: BlockListStep; readonly stepIndex: number }
  | { readonly key: string; readonly kind: "block"; readonly at: number; readonly step: BlockListStep; readonly stepIndex: number; readonly block: BlockListBlock; readonly blockIndex: number };
/** 🎯️ What an event acts on: named blocks, or the plugin's own selection when it reaches beyond the delivered rows. */
type Scope = { readonly blockIds: readonly string[] } | { readonly selection: true };
type Wanted = { readonly key?: string; readonly at: number; readonly extend?: boolean };
type Announcement = { readonly key: UiTranslationKey; readonly params?: Readonly<Record<string, string | number>>; readonly sequence: number };
type Selection = { readonly selected: readonly string[]; readonly anchor: string | undefined };
type RowApi = {
  readonly active: boolean;
  readonly selected: boolean;
  readonly editing: string | undefined;
  readonly title: string;
  readonly helpId: string;
  readonly surfaceDrag: boolean;
  readonly onPick: (event: MouseEvent) => void;
  readonly onKeyDown: (event: KeyboardEvent) => void;
  readonly onFocus: () => void;
  readonly onRename: () => void;
  readonly onEdit: (value: string) => void;
  readonly onEditEnd: (commit: boolean, refocus: boolean) => void;
  readonly onDrag: (event: ReactPointerEvent, hold: boolean) => void;
  readonly onMenu: (x: number, y: number) => void;
  readonly onRemove: () => void;
};
//#endregion Types

//#region Row
/** 📏️ The height a row takes before it has been measured. */
function estimatedHeight(row: Row): number {
  if (row.kind === "block") return 44 + blockListPreviewHeightV1(row.block.preview);
  return (row.step.description ? 56 : 36) + (blockListCountV1(row.step) === 0 ? EMPTY_STEP_HEIGHT : 0);
}

function TitleControl({ rowKey, api, label, children, describedBy }: { readonly rowKey: string; readonly api: RowApi; readonly label: string; readonly children: React.ReactNode; readonly describedBy?: string }) {
  const renameLabel = useLabel("ui.blockList.renameTarget", { target: label });
  if (api.editing !== undefined) {
    return (
      <input
        {...sharedBorderlessBoxProps}
        autoFocus
        aria-label={renameLabel}
        className="min-w-0 flex-1 bg-background text-xs outline outline-1 outline-primary"
        value={api.editing}
        onFocus={(event) => event.currentTarget.select()}
        onChange={(event) => api.onEdit(event.target.value)}
        onPointerDown={(event) => event.stopPropagation()}
        onKeyDown={(event) => {
          event.stopPropagation();
          if (event.nativeEvent.isComposing || (event.key !== "Enter" && event.key !== "Escape")) return;
          event.preventDefault();
          api.onEditEnd(event.key === "Enter", true);
        }}
        onBlur={() => api.onEditEnd(true, false)}
      />
    );
  }
  return (
    <button
      type="button"
      {...sharedBorderlessBoxProps}
      data-bl-focus={rowKey}
      tabIndex={api.active ? 0 : -1}
      aria-pressed={api.selected}
      aria-describedby={describedBy ? `${describedBy} ${api.helpId}` : api.helpId}
      className="min-w-0 flex-1 text-left"
      onClick={api.onPick}
      onDoubleClick={api.onRename}
      onFocus={api.onFocus}
      onKeyDown={api.onKeyDown}
      onKeyUp={(event) => {
        if (event.key === " ") event.preventDefault();
      }}
      onPointerDown={api.surfaceDrag ? (event) => api.onDrag(event, true) : undefined}
    >{children}</button>
  );
}

function RowActions({ api, label }: { readonly api: RowApi; readonly label: string }) {
  const deleteLabel = useLabel("ui.common.delete");
  const moreLabel = useLabel("ui.blockList.moreTarget", { target: label });
  return (
    <>
      <Button aria-label={moreLabel} aria-haspopup="menu" className={cn("shrink-0 px-2", TOUCH_TARGET)} icon="more-horizontal" type="button" variant="outline" tabIndex={api.active ? 0 : -1} onClick={(event: MouseEvent<HTMLElement>) => {
        const rect = event.currentTarget.getBoundingClientRect();
        api.onMenu(rect.left, rect.bottom);
      }} />
      <Button aria-label={`${deleteLabel}: ${label}`} className={cn("shrink-0 px-2", TOUCH_TARGET)} icon="trash-2" type="button" variant="outline" tabIndex={api.active ? 0 : -1} onClick={api.onRemove} />
    </>
  );
}

function Grip({ api }: { readonly api: RowApi }) {
  if (api.surfaceDrag) return <Icon icon="grip-vertical" size="small" />;
  return <DragHandle labelId="ui.tree.drag.sort" className={TOUCH_TARGET} onPointerDown={(event) => api.onDrag(event, false)} onClick={(event) => event.stopPropagation()} />;
}

function onRowContextMenu(api: RowApi) {
  return (event: MouseEvent) => {
    event.preventDefault();
    event.stopPropagation();
    api.onMenu(event.clientX, event.clientY);
  };
}

function BlockCard({ block, kindName, api }: { readonly block: BlockListBlock; readonly kindName: string; readonly api: RowApi }) {
  const requiredLabel = useLabel("ui.blockList.required");
  const marksId = useId();
  const marked = block.required || (block.badges?.length ?? 0) > 0;
  return (
    <SharedBorderRow framed={false} className={cn("semio-block-card bg-transparent", api.selected && "bg-accent/10", api.surfaceDrag && "cursor-grab active:cursor-grabbing")} data-block-id={block.id} onContextMenu={onRowContextMenu(api)}>
      <SharedBorderRowCell className="min-w-0 flex-1 flex-col items-stretch gap-1 p-single">
        <div className="flex min-w-0 items-center gap-2">
          <Grip api={api} />
          <TitleControl rowKey={`block:${block.id}`} api={api} label={api.title} describedBy={marked ? marksId : undefined}>
            <span className="block truncate text-xs font-medium">{api.title}</span>
{" "}
            <span aria-hidden="true" data-bl-kind="" className="block truncate text-xs text-muted-foreground">{kindName}</span>
          </TitleControl>
          {marked ? (
            <span id={marksId} className="flex shrink-0 items-center gap-1 text-xs">
              {block.required ? <span data-bl-required="" title={String(requiredLabel)}><span aria-hidden="true" className="text-danger">*</span><span className="sr-only">{requiredLabel}</span></span> : null}
              {block.badges?.map((badge) => (
                <span key={badge.id} data-bl-badge={badge.id} className="flex max-w-40 items-center gap-1 rounded-sm bg-muted px-1">
                  {badge.iconId ? <Icon icon={badge.iconId as IconName} size="small" /> : null}
                  <span className="truncate">{badge.label}</span>
                </span>
              ))}
            </span>
          ) : null}
        </div>
        {block.description ? <span className="truncate text-xs text-muted-foreground">{block.description}</span> : null}
        {block.preview ? <BlockPreview preview={block.preview} /> : null}
      </SharedBorderRowCell>
      <RowActions api={api} label={api.title} />
    </SharedBorderRow>
  );
}

function StepHeader({ step, api }: { readonly step: BlockListStep; readonly api: RowApi }) {
  return (
    <SharedBorderRow onContextMenu={onRowContextMenu(api)}>
      <SharedBorderRowCell className="min-w-0 flex-1 gap-2 p-single">
        <Grip api={api} />
        <TitleControl rowKey={`step:${step.id}`} api={api} label={api.title}>
          <span className="block truncate text-sm font-medium">{api.title}</span>
        </TitleControl>
      </SharedBorderRowCell>
      <RowActions api={api} label={api.title} />
    </SharedBorderRow>
  );
}

function EmptyStep({ stepId }: { readonly stepId: string }) {
  const label = useLabel("ui.blockList.emptyStep");
  return <div className="p-single text-xs text-muted-foreground" data-shared-border-cell="" data-bl-row="empty" data-bl-step-id={stepId} data-bl-index={0} >{label}</div>;
}
//#endregion Row

//#region Palette
/** 🗃️ Consecutive entries of one group, kept in palette order. */
function paletteRuns(palette: readonly BlockListPaletteEntry[]): readonly { readonly group: string | undefined; readonly entries: readonly BlockListPaletteEntry[] }[] {
  const runs: { group: string | undefined; entries: BlockListPaletteEntry[] }[] = [];
  for (const entry of palette) {
    const run = runs[runs.length - 1];
    if (run && run.group === entry.group) run.entries.push(entry);
    else runs.push({ group: entry.group, entries: [entry] });
  }
  return runs;
}

function PaletteGroup({ name, children }: { readonly name: string; readonly children: React.ReactNode }) {
  const headingId = useId();
  return (
    <div role="group" aria-labelledby={headingId} data-shared-border-cell="">
      <div id={headingId} role="heading" aria-level={3} className="p-single text-2xs font-medium text-muted-foreground">{name}</div>
      {children}
    </div>
  );
}

function PaletteEntryRow({ entry, targetStepId, onAdd }: { readonly entry: BlockListPaletteEntry; readonly targetStepId?: string; readonly onAdd: (stepId: string, kind: string) => void }) {
  const surfaceDrag = useUiDriverDragSurface();
  const { armed, arm } = useNativeDragArm();
  const enabled = targetStepId !== undefined;
  return (
    <div
      draggable={enabled && (surfaceDrag || armed)}
      onDragStart={(event) => {
        if (!enabled) {
          event.preventDefault();
          return;
        }
        event.dataTransfer.setData(PALETTE_DRAG_MIME, entry.blockKind);
        event.dataTransfer.effectAllowed = "copy";
      }}
      data-shared-border-cell=""
      className={cn("flex items-center gap-1 border-0 p-single text-xs", TOUCH_TARGET, enabled && surfaceDrag && "cursor-grab active:cursor-grabbing")}
    >
      {!surfaceDrag && enabled ? <DragHandle labelId="ui.tree.drag.transfer" iconKind="move" onPointerDown={arm} onClick={(event) => event.stopPropagation()} /> : null}
      <button {...sharedBorderlessBoxProps}
        type="button"
        disabled={!enabled}
        className="flex min-w-0 flex-1 items-center gap-1 text-left"
        data-block-kind={entry.blockKind}
        aria-label={entry.label}
        onClick={() => {
          if (targetStepId) onAdd(targetStepId, entry.blockKind);
        }}
        onKeyDown={(event) => {
          if (!targetStepId || (event.key !== "Enter" && event.key !== " ")) return;
          event.preventDefault();
          onAdd(targetStepId, entry.blockKind);
        }}
      >
        <Icon icon={entry.iconId as IconName} size="small" />
        {entry.label}
      </button>
    </div>
  );
}
//#endregion Palette

//#region Announcer
function AnnouncementText({ announcement }: { readonly announcement: Announcement }) {
  const text = useLabel(announcement.key, announcement.params);
  return <>{text}</>;
}
//#endregion Announcer

//#region Component
export function BlockListHost({ node, onAction, requestContextMenu }: ComponentSceneHostProps) {
  const scene = node.blockList;
  const steps = scene?.steps ?? [];
  const palette = scene?.palette ?? [];
  const commands = scene?.commands;
  const can = useCallback((command: BlockListCommand) => commands?.includes(command) ?? false, [commands]);
  const windowInstanceId = useContext(WindowInstanceIdContext);
  const surfaceDrag = useUiDriverDragSurface();
  const helpId = useId();
  const dispatch = useCallback((action: string, args?: Record<string, unknown>) => onAction({ controllerId: node.controllerId, action, args: { surfaceId: node.surfaceId, ...args } }), [node.controllerId, node.surfaceId, onAction]);
  const send = useCallback((action: string, args: Record<string, unknown>) => onAction({ controllerId: node.controllerId, action, args }), [node.controllerId, onAction]);
  const mapContextMenu = useMapContextMenuSpecs(dispatch);
  const shellContextMenuFallback = useShellContextMenuFallback();
  const [menu, setMenu] = useState<{ readonly x: number; readonly y: number; readonly items: readonly ContextMenuItem[]; readonly titleKey: UiTranslationKey } | null>(null);
  const menuTitle = useLabel(menu?.titleKey ?? "ui.surfaceContextMenu.step");
  const stepsLabel = useLabel("ui.blockList.steps");
  const addStepLabel = useLabel("ui.blockList.addStep");
  const emptyListLabel = useLabel("ui.blockList.empty");
  const emptySceneLabel = useLabel("ui.host.emptyScene");
  const helpLabel = useLabel("ui.blockList.keyboardHelp");
  const renameItem = useLabel("ui.blockList.rename");
  const duplicateItem = useLabel("ui.blockList.duplicate");
  const copyItem = useLabel("ui.blockList.copy");
  const cutItem = useLabel("ui.blockList.cut");
  const pasteItem = useLabel("ui.blockList.paste");
  const moveUpItem = useLabel("ui.blockList.moveUp");
  const moveDownItem = useLabel("ui.blockList.moveDown");
  const movePreviousItem = useLabel("ui.blockList.movePreviousStep");
  const moveNextItem = useLabel("ui.blockList.moveNextStep");
  const deleteItem = useLabel("ui.common.delete");

  const [announcement, setAnnouncement] = useState<Announcement | null>(null);
  const announce = useCallback((key: UiTranslationKey, params?: Announcement["params"]) => setAnnouncement((current) => ({ key, params, sequence: (current?.sequence ?? 0) + 1 })), []);

  //#region Space
  const windowed = steps.some((step) => step.blockCount !== undefined);
  const { rows, bases, total } = useMemo(() => {
    const rows: Row[] = [];
    const bases: number[] = [];
    let total = 0;
    steps.forEach((step, stepIndex) => {
      const offset = step.blockOffset ?? 0;
      bases.push(total);
      rows.push({ key: `step:${step.id}`, kind: "step", at: total, step, stepIndex });
      step.blocks.forEach((block, index) => rows.push({ key: `block:${block.id}`, kind: "block", at: total + 1 + offset + index, step, stepIndex, block, blockIndex: offset + index }));
      total += 1 + blockListCountV1(step);
    });
    return { rows, bases, total };
  }, [steps]);
  const rowIndex = useMemo(() => new Map(rows.map((row) => [row.key, row])), [rows]);
  const rowAt = useMemo(() => new Map(rows.map((row) => [row.at, row])), [rows]);
  const order = useMemo(() => blockListOrderV1(steps), [steps]);
  const allBlocks = total - steps.length;
  /** 🔎️ Whether every block row from one row to the other has been delivered. */
  const delivered = useCallback(
    (from: number, to: number) =>
      steps.every((step, index) => {
        const first = bases[index]! + 1;
        const low = Math.max(from, first);
        const high = Math.min(to + 1, first + blockListCountV1(step));
        const loaded = first + (step.blockOffset ?? 0);
        return low >= high || (low >= loaded && high <= loaded + step.blocks.length);
      }),
    [bases, steps],
  );
  //#endregion Space

  //#region Selection
  const published = [...new Set([...(scene?.selectedIds ?? []), ...(scene?.selectedId ? [scene.selectedId] : [])])];
  const publishedKey = JSON.stringify([scene?.selectedIds ?? null, scene?.selectedId ?? null, scene?.selectedCount ?? null, windowed ? [order[0], order.length] : null]);
  const [held, setHeld] = useState<Selection & { readonly from: string }>({ selected: published, anchor: published[0], from: publishedKey });
  if (held.from !== publishedKey) {
    const listed = scene?.selectedIds !== undefined || scene?.selectedCount !== undefined;
    if (windowed && listed) {
      const beyond = (scene?.selectedCount ?? 0) > published.length ? held.selected.filter((id) => !rowIndex.has(`block:${id}`) && !blockListNamesStepV1(id, steps)) : [];
      setHeld({ selected: [...beyond, ...published], anchor: held.anchor ?? published[0], from: publishedKey });
    } else {
      const keeps = scene?.selectedIds === undefined && scene?.selectedId !== undefined && held.selected.includes(scene.selectedId);
      setHeld(keeps || (windowed && !listed) ? { ...held, from: publishedKey } : { selected: published, anchor: published[0], from: publishedKey });
    }
  }
  const selected = held.selected;
  const selectedSet = useMemo(() => new Set(selected), [selected]);
  const loadedSelected = useMemo(() => order.filter((id) => selectedSet.has(id)), [order, selectedSet]);
  const beyondWindow = windowed && ((scene?.selectedCount ?? 0) > loadedSelected.length || selected.some((id) => !rowIndex.has(`block:${id}`) && !blockListNamesStepV1(id, steps)));
  const selectedTotal = Math.max(loadedSelected.length, scene?.selectedCount ?? 0, selected.filter((id) => !blockListNamesStepV1(id, steps)).length);
  const anchorAt = useRef(0);
  anchorAt.current = rowIndex.get(`block:${held.anchor}`)?.at ?? anchorAt.current;
  const domainId = scene?.domainId;
  const targetOf = useCallback((id: string) => steps.find((step) => blockListStepKeyV1(step.id) === id)?.target ?? steps.flatMap((step) => step.blocks).find((block) => block.id === id)?.target ?? steps.find((step) => step.id === id)?.target, [steps]);
  const select = useCallback(
    (next: Selection, merge: "replace" | "invertive", targets: readonly string[]) => {
      setHeld((current) => ({ ...next, from: current.from }));
      if (next.selected.length > 1) announce("ui.blockList.selected", { number: next.selected.length });
      if (!domainId) return;
      const wanted = new Set(targets);
      const addresses = targets.length === 1 ? [targetOf(targets[0]!)] : steps.flatMap((step) => step.blocks).filter((block) => wanted.has(block.id)).map((block) => block.target);
      const found = addresses.filter((address) => address !== undefined);
      if (found.length > 0) send("interactionSelect", { domainId, targets: JSON.stringify(found), merge, method: "pick" });
    },
    [announce, domainId, send, steps, targetOf],
  );
  const pickBlock = (id: string, modifiers: { readonly shift?: boolean; readonly toggle?: boolean }) => {
    const to = rowIndex.get(`block:${id}`)!.at;
    const anchor = held.anchor;
    if (modifiers.shift && windowed && anchor !== undefined && !(rowIndex.has(`block:${anchor}`) && delivered(Math.min(anchorAt.current, to), Math.max(anchorAt.current, to)))) {
      const low = Math.min(anchorAt.current, to);
      const high = Math.max(anchorAt.current, to);
      const between = order.filter((entry) => rowIndex.get(`block:${entry}`)!.at >= low && rowIndex.get(`block:${entry}`)!.at <= high);
      setHeld((current) => ({ selected: between, anchor, from: current.from }));
      return send("selectRange", { fromId: anchor, toId: id });
    }
    const result = blockListPickV1(selected.filter((entry) => !blockListNamesStepV1(entry, steps)), anchor, order, id, modifiers);
    select(result, result.merge, result.targets);
  };
  const pickStep = (id: string, toggle: boolean) => {
    const result = blockListPickV1(selected, undefined, [], blockListStepKeyV1(id), { toggle });
    select({ selected: result.selected, anchor: undefined }, result.merge, result.targets);
  };
  const selectAll = () => {
    if (order.length >= allBlocks) return select({ selected: order, anchor: order[0] }, "replace", order);
    setHeld((current) => ({ selected: order, anchor: order[0], from: current.from }));
    send("selectAllBlocks", {});
    announce("ui.blockList.selected", { number: allBlocks });
  };
  const scopeOf = (id: string): Scope => (selectedSet.has(id) ? (beyondWindow ? { selection: true } : { blockIds: loadedSelected }) : { blockIds: [id] });
  const sizeOf = (scope: Scope) => ("blockIds" in scope ? scope.blockIds.length : selectedTotal);
  //#endregion Selection

  //#region Rows
  const [focusKey, setFocusKey] = useState<string | undefined>(undefined);
  const primary = selected[selected.length - 1];
  const [viewport, setViewport] = useState({ top: 0, height: 0 });
  const viewportHeight = viewport.height || VIEWPORT_FALLBACK;
  const scrollRef = useRef<HTMLDivElement | null>(null);
  /** 📜️ The scroll position the next range is judged by; the state above only asks for a render. */
  const scrolledTo = useRef(0);
  const scrollTo = useCallback((top: number, height?: number) => {
    scrolledTo.current = top;
    setViewport((current) => ({ top, height: height ?? current.height }));
  }, []);
  const measured = useRef(new Map<string, number>());
  const [measure, setMeasure] = useState(0);
  const space = useMemo(() => blockListSpaceV1(total, scene?.rowExtent ?? UNSEEN_ROW_EXTENT, rows.map((row) => ({ at: row.at, height: measured.current.get(row.key) ?? estimatedHeight(row) }))), [rows, total, scene?.rowExtent, measure]);
  const range = blockListWindowV1(space, viewport.top, viewportHeight, OVERSCAN);
  const anchored = useRef(space);
  /** ⚓️ Keeps the row at the top edge in place when delivered or measured rows change the space above it. */
  useLayoutEffect(() => {
    const previous = anchored.current;
    anchored.current = space;
    const before = scrolledTo.current;
    if (previous === space || before === 0) return;
    const at = previous.at(before);
    const top = space.top(at) + before - previous.top(at);
    if (Math.abs(top - before) < 1) return;
    if (scrollRef.current) scrollRef.current.scrollTop = top;
    scrollTo(top);
  }, [space]);
  const activeKey =
    focusKey !== undefined && rowIndex.has(focusKey) ? focusKey : primary !== undefined && rowIndex.has(`block:${primary}`) ? `block:${primary}` : (rows.find((row) => row.at >= range.start) ?? rows[0])?.key;
  const activeRow = activeKey === undefined ? undefined : rowIndex.get(activeKey);
  const activeRef = useRef(activeRow);
  activeRef.current = activeRow;
  const focusAt = useRef(0);
  focusAt.current = (focusKey === undefined ? activeRow : rowIndex.get(focusKey))?.at ?? focusAt.current;
  const wantedFocus = useRef<string | null>(null);
  const wanted = useRef<Wanted | null>(null);
  const revealed = useRef<Wanted | null>(null);
  const hasFocus = useRef(false);
  const focusRow = useCallback((key: string) => {
    wantedFocus.current = key;
    setFocusKey(key);
  }, []);
  const rowElement = (key: string) => [...(scrollRef.current?.querySelectorAll<HTMLElement>("[data-bl-focus]") ?? [])].find((element) => element.dataset.blFocus === key);
  const reveal = (at: number) => {
    const top = Math.max(0, space.top(at) - viewportHeight / 2);
    if (scrollRef.current) scrollRef.current.scrollTop = top;
    scrollTo(top);
  };
  const extendTo = (row: Row) => {
    if (row.kind !== "block") return;
    if (held.anchor === undefined) return select({ selected: [row.block.id], anchor: row.block.id }, "replace", [row.block.id]);
    pickBlock(row.block.id, { shift: true });
  };
  /** 🧭️ Focuses the row at one position of the row space, scrolling it into the delivered window first when needed. */
  const goTo = (at: number, extend: boolean) => {
    const target = Math.max(0, Math.min(total - 1, at));
    const row = rowAt.get(target);
    focusAt.current = target;
    if (row) {
      focusRow(row.key);
      if (extend) extendTo(row);
      return;
    }
    wanted.current = { at: target, extend };
    reveal(target);
  };
  useLayoutEffect(() => {
    const pending = wanted.current;
    if (!pending) return;
    const row = (pending.key === undefined ? undefined : rowIndex.get(pending.key)) ?? (pending.key === undefined || !windowed ? rowAt.get(Math.min(total - 1, pending.at)) : undefined);
    if (row) {
      wanted.current = null;
      focusRow(row.key);
      if (pending.extend) extendTo(row);
    } else if (revealed.current !== pending) {
      revealed.current = pending;
      reveal(Math.max(0, Math.min(total - 1, pending.at)));
    }
  });
  useLayoutEffect(() => {
    const element = wantedFocus.current === null ? undefined : rowElement(wantedFocus.current);
    if (element) {
      wantedFocus.current = null;
      element.focus();
      element.scrollIntoView?.({ block: "nearest" });
    } else if (hasFocus.current && document.activeElement === document.body) scrollRef.current?.focus({ preventScroll: true });
  });
  useLayoutEffect(() => {
    let changed = false;
    for (const element of scrollRef.current?.querySelectorAll<HTMLElement>("[data-bl-measure]") ?? []) {
      const height = element.offsetHeight;
      if (height > 0 && measured.current.get(element.dataset.blMeasure!) !== height) {
        measured.current.set(element.dataset.blMeasure!, height);
        changed = true;
      }
    }
    if (changed) setMeasure((value) => value + 1);
  });
  useEffect(() => {
    const scroll = scrollRef.current;
    if (!scroll || typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(() => setViewport((current) => ({ ...current, height: scroll.clientHeight })));
    observer.observe(scroll);
    return () => observer.disconnect();
  }, []);
  const requested = useRef<{ readonly first: number; readonly end: number; readonly answeredBy: string } | null>(null);
  useEffect(() => {
    if (!windowed || total === 0) return;
    const seen = blockListWindowV1(space, scrolledTo.current, viewportHeight, 0);
    const low = Math.max(0, seen.start - REQUEST_MARGIN);
    const high = Math.min(total - 1, seen.end + REQUEST_MARGIN);
    if (delivered(low, high)) return;
    const answeredBy = `${order[0]}:${order.length}:${total}`;
    const pending = requested.current;
    if (pending && pending.answeredBy === answeredBy && low >= pending.first && high < pending.end) return;
    const first = Math.max(0, seen.start - 2 * REQUEST_MARGIN);
    const count = seen.end - seen.start + 4 * REQUEST_MARGIN;
    requested.current = { first, end: first + count, answeredBy };
    send("showRows", { first, count });
  }, [delivered, order, send, space, total, viewport.top, viewportHeight, windowed]);
  //#endregion Rows

  //#region Editing
  const [editing, setEditing] = useState<{ readonly key: string; readonly value: string } | null>(null);
  const editingRef = useRef(editing);
  editingRef.current = editing;
  const restore = useRef<Wanted | null>(null);
  useLayoutEffect(() => {
    const pending = restore.current;
    if (!pending) return;
    restore.current = null;
    const holder = document.activeElement;
    if (holder === null || holder === document.body || scrollRef.current?.contains(holder)) wanted.current = pending;
  }, [steps]);
  const titleOf = (row: Row) => (row.kind === "block" ? row.block.label : row.step.title);
  const canRename = (row: Row) => can(row.kind === "step" ? "renameStep" : "renameBlock");
  const startRename = (row: Row) => {
    if (canRename(row)) setEditing({ key: row.key, value: titleOf(row) });
  };
  const endRename = (row: Row, commit: boolean, refocus: boolean) => {
    const current = editingRef.current;
    if (!current) return;
    editingRef.current = null;
    setEditing(null);
    if (refocus) focusRow(current.key);
    const title = current.value.trim();
    if (!commit) return announce("ui.blockList.renameCancelled");
    if (title === "" || title === titleOf(row)) return;
    if (row.kind === "block") send("renameBlock", { stepId: row.step.id, blockId: row.block.id, title });
    else send("renameStep", { stepId: row.step.id, title });
    announce("ui.blockList.renamed", { target: title });
  };
  //#endregion Editing

  //#region Commands
  const emit = (events: readonly BlockListEventV1[]) => {
    for (const event of events) send(event.action, { ...event.args });
  };
  const moveBlocks = (ids: readonly string[], place: BlockListPlaceV1) => {
    const events = blockListMoveEventsV1(steps, ids, place, can("moveBlocks"));
    if (events.length === 0) return;
    const moved = new Set(ids);
    const to = steps.findIndex((step) => step.id === place.toStepId);
    const destination = steps[to]!;
    const earlier = steps.slice(0, to).reduce((sum, step) => sum + blockListPositionsV1(step, moved).length, 0);
    const active = activeRef.current;
    if (active?.kind === "block") restore.current = { key: active.key, at: bases[to]! - earlier + 1 + place.index + Math.max(0, ids.indexOf(active.block.id)) };
    emit(events);
    const total = blockListCountV1(destination) - blockListPositionsV1(destination, moved).length + ids.length;
    const block = steps.flatMap((step) => step.blocks).find((candidate) => candidate.id === ids[0]);
    if (ids.length > 1) announce("ui.blockList.movedMany", { number: ids.length, step: destination.title });
    else announce("ui.blockList.moved", { target: block?.label ?? "", position: place.index + 1, total, step: destination.title });
  };
  const moveStep = (stepId: string, index: number) => {
    const from = steps.findIndex((step) => step.id === stepId);
    if (from < 0 || index === from || index < 0 || index >= steps.length) return;
    restore.current = { key: `step:${stepId}`, at: 0 };
    send("moveStep", { stepId, index });
    announce("ui.blockList.moved", { target: steps[from]!.title, position: index + 1, total: steps.length, step: String(stepsLabel) });
  };
  const moveRow = (row: Row, direction: "up" | "down" | "previousStep" | "nextStep") => {
    if (row.kind === "step") return moveStep(row.step.id, row.stepIndex + (direction === "up" || direction === "previousStep" ? -1 : 1));
    const scope = scopeOf(row.block.id);
    if ("selection" in scope) {
      restore.current = { key: row.key, at: row.at };
      send("moveBlocks", { selection: true, direction });
      return announce("ui.blockList.movedMany", { number: selectedTotal, step: row.step.title });
    }
    const place = blockListMoveTargetV1(steps, scope.blockIds, direction);
    if (place) moveBlocks(scope.blockIds, place);
  };
  /** 🫳️ Drops the plugin's whole selection next to a delivered block, which needs no position in the unseen rows. */
  const dropSelection = (toStepId: string, index: number) => {
    const to = steps.find((step) => step.id === toStepId)!;
    let before = 0;
    const kept = to.blocks.flatMap((block, local) => {
      if (selectedSet.has(block.id)) {
        before++;
        return [];
      }
      return [{ id: block.id, rank: (to.blockOffset ?? 0) + local - before }];
    });
    const previous = kept.find((block) => block.rank === index - 1);
    const next = kept.find((block) => block.rank === index);
    if (index > 0 && !previous && !next) return;
    send("moveBlocks", { selection: true, toStepId, ...(previous ? { afterBlockId: previous.id } : index > 0 ? { beforeBlockId: next!.id } : {}) });
    announce("ui.blockList.movedMany", { number: selectedTotal, step: to.title });
  };
  const removeRow = (row: Row) => {
    if (row.kind === "step") {
      restore.current = { at: row.at };
      send("removeStep", { stepId: row.step.id });
      return announce("ui.blockList.removed", { number: 1 });
    }
    const scope = scopeOf(row.block.id);
    const gone = "blockIds" in scope ? scope.blockIds : loadedSelected;
    restore.current = { at: row.at - gone.filter((id) => rowIndex.get(`block:${id}`)!.at < row.at).length };
    if ("selection" in scope || (scope.blockIds.length > 1 && can("removeBlocks"))) send("removeBlocks", { ...scope });
    else for (const id of scope.blockIds) send("removeBlock", { stepId: rowIndex.get(`block:${id}`)!.step.id, blockId: id });
    announce("ui.blockList.removed", { number: sizeOf(scope) });
  };
  const duplicateRow = (row: Row) => {
    if (row.kind === "step") {
      if (!can("duplicateStep")) return false;
      send("duplicateStep", { stepId: row.step.id });
      announce("ui.blockList.duplicated", { number: 1 });
      return true;
    }
    if (!can("duplicateBlocks")) return false;
    const scope = scopeOf(row.block.id);
    send("duplicateBlocks", { ...scope });
    announce("ui.blockList.duplicated", { number: sizeOf(scope) });
    return true;
  };
  const clipRow = (row: Row, command: "copyBlocks" | "cutBlocks") => {
    if (row.kind !== "block" || !can(command)) return false;
    const scope = scopeOf(row.block.id);
    if (command === "cutBlocks") restore.current = { at: row.at };
    send(command, { ...scope });
    announce(command === "copyBlocks" ? "ui.blockList.copied" : "ui.blockList.cutDone", { number: sizeOf(scope) });
    return true;
  };
  /** 📋️ A plugin that maps no block clipboard commands but names `clipboard` gets the framework's verbs over the selection. */
  const frameworkClip = (verb: "copy" | "cut" | "paste") => send(verb, windowInstanceId ? { windowId: windowInstanceId } : {});
  const pasteAt = (row: Row) => {
    if (!can("pasteBlocks")) return false;
    send("pasteBlocks", { stepId: row.step.id, index: row.kind === "block" ? row.blockIndex + 1 : blockListCountV1(row.step) });
    announce("ui.blockList.pasted");
    return true;
  };
  const addStep = () => send("addStep", {});
  const addBlock = (stepId: string, kind: string, index?: number) => send("addBlock", index === undefined || !can("addBlockAt") ? { stepId, kind } : { stepId, kind, index });
  //#endregion Commands

  //#region Menu
  const openRowMenu = (row: Row, x: number, y: number) => {
    if (row.kind === "block" && !selectedSet.has(row.block.id)) pickBlock(row.block.id, {});
    const entry = (id: string, label: ContextMenuItem["label"], icon: IconName, onSelect: () => void, shown = true): ContextMenuItem[] => (shown ? [{ id, label, icon, onSelect }] : []);
    const items: ContextMenuItem[] = [
      ...entry("block-list.rename", renameItem, "pencil", () => startRename(row), canRename(row)),
      ...entry("block-list.duplicate", duplicateItem, "copy", () => duplicateRow(row), can(row.kind === "step" ? "duplicateStep" : "duplicateBlocks")),
      ...entry("block-list.copy", copyItem, "clipboard", () => (can("copyBlocks") ? clipRow(row, "copyBlocks") : frameworkClip("copy")), row.kind === "block" && (can("copyBlocks") || can("clipboard"))),
      ...entry("block-list.cut", cutItem, "scissors", () => (can("cutBlocks") ? clipRow(row, "cutBlocks") : frameworkClip("cut")), row.kind === "block" && (can("cutBlocks") || can("clipboard"))),
      ...entry("block-list.paste", pasteItem, "clipboard-check", () => (can("pasteBlocks") ? pasteAt(row) : frameworkClip("paste")), can("pasteBlocks") || can("clipboard")),
      ...entry("block-list.move-up", moveUpItem, "arrow-up", () => moveRow(row, "up")),
      ...entry("block-list.move-down", moveDownItem, "arrow-down", () => moveRow(row, "down")),
      ...entry("block-list.move-previous", movePreviousItem, "arrow-up", () => moveRow(row, "previousStep"), row.kind === "block"),
      ...entry("block-list.move-next", moveNextItem, "arrow-down-to-line", () => moveRow(row, "nextStep"), row.kind === "block"),
      { id: "block-list.delete", label: deleteItem, icon: "trash-2", destructive: true, onSelect: () => removeRow(row) },
    ];
    setMenu({ x, y, items, titleKey: row.kind === "step" ? "ui.surfaceContextMenu.step" : "ui.surfaceContextMenu.block" });
  };
  /** 🖱️ The surface menu of the empty area: `BlockListScene` names no plugin pick, so `hits` and `selection` stay empty. */
  const onContextMenu = useCallback(
    (event: MouseEvent<HTMLDivElement>): void => {
      if (!requestContextMenu) return;
      event.preventDefault();
      event.stopPropagation();
      const point = { x: event.clientX, y: event.clientY };
      void (async () => {
        const result = await openSurfaceContextMenu(
          requestContextMenu,
          { menu: { id: "blockList", args: null }, surface: { surfaceId: node.surfaceId, kind: "blockList", hits: [], selection: [] }, windowInstanceId: windowInstanceId ?? undefined, point },
          mapContextMenu,
          shellContextMenuFallback,
        );
        setMenu({ ...point, ...result });
      })();
    },
    [mapContextMenu, node.surfaceId, requestContextMenu, shellContextMenuFallback, windowInstanceId],
  );
  //#endregion Menu

  //#region Keyboard
  const moveFocus = (intent: BlockListIntentV1, at: number) => {
    if (intent === "focusNext" || intent === "extendNext") goTo(at + 1, intent === "extendNext");
    else if (intent === "focusPrevious" || intent === "extendPrevious") goTo(at - 1, intent === "extendPrevious");
    else if (intent === "focusFirst") goTo(0, false);
    else if (intent === "focusLast") goTo(total - 1, false);
    else return false;
    return true;
  };
  const onRowKeyDown = (row: Row, event: KeyboardEvent) => {
    const intent = blockListKeyIntentV1(event);
    if (!intent) return;
    let handled = true;
    switch (intent) {
      case "rename":
        handled = canRename(row);
        startRename(row);
        break;
      case "toggle":
        if (row.kind === "block") pickBlock(row.block.id, { toggle: true });
        else pickStep(row.step.id, true);
        break;
      case "selectAll":
        selectAll();
        break;
      case "moveUp":
        moveRow(row, "up");
        break;
      case "moveDown":
        moveRow(row, "down");
        break;
      case "movePreviousStep":
        moveRow(row, "previousStep");
        break;
      case "moveNextStep":
        moveRow(row, "nextStep");
        break;
      case "remove":
        removeRow(row);
        break;
      case "duplicate":
        handled = duplicateRow(row);
        break;
      case "copy":
        handled = clipRow(row, "copyBlocks");
        break;
      case "cut":
        handled = clipRow(row, "cutBlocks");
        break;
      case "paste":
        handled = pasteAt(row);
        break;
      case "clear":
        handled = selected.length > 0 || (scene?.selectedCount ?? 0) > 0;
        if (handled) {
          setHeld((current) => ({ selected: [], anchor: undefined, from: current.from }));
          if (domainId) send("clearSelection", {});
        }
        break;
      case "menu": {
        const rect = event.currentTarget.getBoundingClientRect();
        openRowMenu(row, rect.left, rect.bottom);
        break;
      }
      default:
        handled = moveFocus(intent, row.at);
    }
    if (!handled) return;
    event.preventDefault();
    event.stopPropagation();
  };
  /** ⌨️ Keeps the arrow keys working while the focused row has scrolled out of the delivered window. */
  const onListKeyDown = (event: KeyboardEvent) => {
    if (event.target !== event.currentTarget) return;
    const intent = blockListKeyIntentV1(event);
    if (!intent || !moveFocus(intent, focusAt.current)) return;
    event.preventDefault();
    event.stopPropagation();
  };
  //#endregion Keyboard

  //#region Dragging
  const drag = useBlockListDragV1(
    scrollRef,
    steps,
    (subject, drop) => {
      if (subject.kind === "step") moveStep(subject.ids[0]!, drop.index);
      else if (beyondWindow && selectedSet.has(subject.ids[0]!)) dropSelection(drop.stepId, drop.index);
      else moveBlocks(subject.ids, { toStepId: drop.stepId, index: drop.index });
    },
    () => announce("ui.blockList.dragCancelled"),
  );
  const [paletteDrop, setPaletteDrop] = useState<BlockListInsertionV1 | undefined>(undefined);
  const paletteSubject: BlockListDragSubjectV1 = { kind: "block", ids: [] };
  const carriesKind = (event: React.DragEvent) => Array.from(event.dataTransfer.types ?? [PALETTE_DRAG_MIME]).includes(PALETTE_DRAG_MIME);
  const insertionTop = drag.insertion?.drop?.top ?? paletteDrop?.top;
  //#endregion Dragging

  if (!scene) return <div className="semio-block-list-empty">{emptySceneLabel}</div>;

  const api = (row: Row): RowApi => ({
    active: row.key === activeKey,
    selected: row.kind === "block" ? selectedSet.has(row.block.id) : blockListStepSelectedV1(selectedSet, row.step.id, steps),
    editing: editing?.key === row.key ? editing.value : undefined,
    title: titleOf(row),
    helpId,
    surfaceDrag,
    onPick: (event) => {
      event.stopPropagation();
      if (drag.dragged.current) {
        drag.dragged.current = false;
        return;
      }
      setFocusKey(row.key);
      if (row.kind === "block") pickBlock(row.block.id, { shift: event.shiftKey, toggle: event.metaKey || event.ctrlKey });
      else pickStep(row.step.id, event.metaKey || event.ctrlKey);
    },
    onKeyDown: (event) => onRowKeyDown(row, event),
    onFocus: () => setFocusKey(row.key),
    onRename: () => startRename(row),
    onEdit: (value) => setEditing({ key: row.key, value }),
    onEditEnd: (commit, refocus) => endRename(row, commit, refocus),
    onDrag: (event, hold) => drag.start(row.kind === "block" ? { kind: "block", ids: selectedSet.has(row.block.id) ? loadedSelected : [row.block.id] } : { kind: "step", ids: [row.step.id] }, event, hold),
    onMenu: (x, y) => openRowMenu(row, x, y),
    onRemove: () => removeRow(row),
  });

  const shown = (at: number) => (at >= range.start && at < range.end) || at === activeRow?.at;
  const spacer = (key: string, from: number, to: number) => <li key={key} aria-hidden="true" role="presentation" data-bl-spacer="" style={{ height: space.top(to) - space.top(from) }} />;
  const list: React.ReactNode[] = [];
  let skippedFrom = -1;
  steps.forEach((step, stepIndex) => {
    const base = bases[stepIndex]!;
    const end = base + 1 + blockListCountV1(step);
    if (!(base < range.end && end > range.start) && !(activeRow && activeRow.stepIndex === stepIndex)) {
      if (skippedFrom < 0) skippedFrom = base;
      return;
    }
    if (skippedFrom >= 0) list.push(spacer(`gap:${step.id}`, skippedFrom, base));
    skippedFrom = -1;
    const header = rowIndex.get(`step:${step.id}`)!;
    const blocks: React.ReactNode[] = [];
    let cursor = base + 1;
    step.blocks.forEach((block) => {
      const row = rowIndex.get(`block:${block.id}`) as Extract<Row, { kind: "block" }>;
      if (!shown(row.at)) return;
      if (row.at > cursor) blocks.push(spacer(`gap:${row.key}`, cursor, row.at));
      cursor = row.at + 1;
      blocks.push(
        <li key={row.key} aria-setsize={blockListCountV1(step)} aria-posinset={row.blockIndex + 1} data-shared-border-cell="" data-bl-row="block" data-bl-step-id={step.id} data-bl-index={row.blockIndex} data-bl-measure={row.key} style={{ opacity: drag.insertion?.subject.ids.includes(block.id) ? 0.5 : 1 }}>
          <BlockCard block={block} kindName={palette.find((entry) => entry.blockKind === block.kind)?.label ?? block.kind} api={api(row)} />
        </li>,
      );
    });
    if (end > cursor) blocks.push(spacer(`tail:${step.id}`, cursor, end));
    list.push(
      <li key={step.id} aria-setsize={steps.length} aria-posinset={stepIndex + 1} data-shared-border-cell="" data-bl-step={step.id} data-bl-step-index={stepIndex} style={{ opacity: drag.insertion?.subject.ids.includes(step.id) ? 0.5 : 1 }}>
        <SharedBorderRow orientation="vertical" framed={false} className={cn("semio-step-card bg-transparent", blockListStepSelectedV1(selectedSet, step.id, steps) && "bg-accent/10")} data-step-id={step.id}>
          <div data-shared-border-cell="" data-bl-row="step" data-bl-step-id={step.id} data-bl-index={stepIndex} data-bl-measure={header.key}>
            <StepHeader step={step} api={api(header)} />
            {step.description ? <SharedBorderRowCell className="p-single text-xs text-muted-foreground">{step.description}</SharedBorderRowCell> : null}
            {blockListCountV1(step) === 0 ? <EmptyStep stepId={step.id} /> : null}
          </div>
          {blockListCountV1(step) === 0 ? null : <ul aria-label={step.title} className="m-0 list-none p-0" data-shared-border-cell="">{blocks}</ul>}
        </SharedBorderRow>
      </li>,
    );
  });
  if (skippedFrom >= 0) list.push(spacer("gap:end", skippedFrom, total));

  return (
    <SharedBorderRow className="semio-block-list-host h-full min-h-0 w-full" data-surface-id={node.surfaceId} onContextMenu={onContextMenu}>
      <div
        ref={scrollRef}
        data-shared-border-cell=""
        data-block-list-scroll=""
        tabIndex={-1}
        className="min-h-0 min-w-0 flex-1 overflow-auto [overflow-anchor:none]"
        onKeyDown={onListKeyDown}
        onFocus={() => (hasFocus.current = true)}
        onBlur={(event) => {
          if (event.relatedTarget !== null && !event.currentTarget.contains(event.relatedTarget as Node)) hasFocus.current = false;
        }}
        onScroll={(event) => scrollTo(event.currentTarget.scrollTop, event.currentTarget.clientHeight)}
        onDragOver={(event) => {
          if (!carriesKind(event)) return;
          event.preventDefault();
          event.dataTransfer.dropEffect = "copy";
          setPaletteDrop(blockListInsertionAtV1(event.currentTarget, steps, paletteSubject, event.clientY));
        }}
        onDragLeave={(event) => {
          if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setPaletteDrop(undefined);
        }}
        onDrop={(event) => {
          event.preventDefault();
          setPaletteDrop(undefined);
          const kind = event.dataTransfer.getData(PALETTE_DRAG_MIME);
          const drop = kind ? blockListInsertionAtV1(event.currentTarget, steps, paletteSubject, event.clientY) : undefined;
          if (drop) addBlock(drop.stepId, kind, drop.index);
        }}
      >
        <SharedBorderRow orientation="vertical" framed={false} className="relative min-w-0">
          <SharedBorderRow>
            <SharedBorderRowCell className="flex-1 text-sm font-medium">{stepsLabel}</SharedBorderRowCell>
            <Button className={cn("shrink-0 px-2", TOUCH_TARGET)} icon="plus" text={addStepLabel} type="button" variant="outline" onClick={addStep} />
          </SharedBorderRow>
          {steps.length === 0 ? (
            <div data-bl-empty="" data-shared-border-cell="" className="flex flex-col items-center gap-2 p-double text-sm text-muted-foreground">
              <span>{emptyListLabel}</span>
              <Button className={TOUCH_TARGET} icon="plus" text={addStepLabel} type="button" variant="outline" onClick={addStep} />
            </div>
          ) : (
            <ul aria-label={String(stepsLabel)} className="m-0 list-none p-0" data-shared-border-cell="">{list}</ul>
          )}
          {insertionTop === undefined ? null : <div aria-hidden="true" data-bl-insertion="" className="pointer-events-none absolute inset-x-0 z-10 h-0.5 bg-primary" style={{ top: insertionTop }} />}
        </SharedBorderRow>
      </div>
      <SharedBorderRow orientation="vertical" framed={false} className="semio-palette shrink-0">
        {paletteRuns(palette).map((run, index) => {
          const entries = run.entries.map((entry) => <PaletteEntryRow key={entry.blockKind} entry={entry} targetStepId={blockListPaletteTargetStepIdV1(steps, primary ?? scene.selectedId)} onAdd={addBlock} />);
          return run.group === undefined ? <React.Fragment key={index}>{entries}</React.Fragment> : <PaletteGroup key={index} name={run.group}>{entries}</PaletteGroup>;
        })}
      </SharedBorderRow>
      <span id={helpId} className="sr-only">{helpLabel}</span>
      <span role="status" aria-live="polite" aria-atomic="true" className="sr-only" data-bl-announcement="">
        {announcement ? <AnnouncementText key={announcement.sequence} announcement={announcement} /> : null}
      </span>
      <ContextMenuController
        title={menuTitle}
        open={menu != null}
        position={menu ?? { x: 0, y: 0 }}
        items={menu?.items ?? []}
        onOpenChange={(open) => {
          if (!open) setMenu(null);
        }}
      />
    </SharedBorderRow>
  );
}
//#endregion Component
//#endregion 🔖️BlockListHost
