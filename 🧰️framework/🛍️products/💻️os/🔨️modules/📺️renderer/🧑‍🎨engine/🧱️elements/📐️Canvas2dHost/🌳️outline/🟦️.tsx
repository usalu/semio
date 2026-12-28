/** 🌳️ The accessible selection outline of a scene as a multi-select listbox, with live announcements. */
import { canvas2dLayerRecords } from "@semio-tech/framework";
import { useEffect, useId, useRef, useState, type KeyboardEvent } from "../../⚛️react-port/🟦️.ts";

export type CanvasOutlineRowV1 = { readonly id: string; readonly label: string; readonly selected: boolean };
type OutlinePageRouteV1 =
  | { readonly action: string; readonly domainId?: never; readonly granularity?: never; readonly keep?: never }
  | { readonly action?: never; readonly domainId: string; readonly granularity: string; readonly keep: readonly string[] };

export type CanvasOutlineV1 = {
  readonly label: string;
  readonly hint: string;
  readonly domainId: string;
  readonly granularity: string;
  readonly total: number;
  readonly offset: number;
  readonly rows: readonly CanvasOutlineRowV1[];
  readonly before: string | null;
  readonly after: string | null;
  readonly summary: string;
  readonly page: OutlinePageRouteV1 & { readonly anchor: string; readonly step: number; readonly earlier?: string; readonly later?: string };
};

export type CanvasOutlineStepV1 = {
  readonly activeId: string;
  readonly select: { readonly id: string; readonly merge: "replace" | "invertive" } | null;
  readonly page: number | null;
  readonly leave: boolean;
  readonly handled: boolean;
};

function validSelectionOutlineV1(outline: CanvasOutlineV1 | null | undefined): outline is CanvasOutlineV1 {
  if (!outline || !outline.page || typeof outline.page !== "object") return false;
  const { page, rows, before, after, offset, total } = outline;
  const validRoute = page.action === undefined
    ? typeof page.domainId === "string" && typeof page.granularity === "string" && Array.isArray(page.keep) && page.keep.every((id) => typeof id === "string")
    : typeof page.action === "string" && page.action.length > 0 && page.domainId === undefined && page.granularity === undefined && page.keep === undefined;
  return validRoute
    && [outline.label, outline.hint, outline.summary, outline.domainId, outline.granularity, page.anchor].every((value) => typeof value === "string")
    && Number.isInteger(offset) && offset >= 0 && Number.isInteger(total) && total >= 0
    && (before === null || typeof before === "string") && (after === null || typeof after === "string")
    && Number.isFinite(page.step)
    && [page.earlier, page.later].every((label) => label === undefined || (typeof label === "string" && label.length > 0))
    && Array.isArray(rows) && rows.every((row) => row && typeof row.id === "string" && typeof row.label === "string" && typeof row.selected === "boolean");
}

/** 🔎️ The outline the app declared on its meta layer, `null` when it carries none. */
export function canvasOutlineV1(layersJson: string | undefined): CanvasOutlineV1 | null {
  if (!layersJson) return null;
  try {
    const records = canvas2dLayerRecords(layersJson) as readonly { readonly role?: string; readonly outline?: CanvasOutlineV1 }[];
    const outline = records.find((record) => record.role === "meta" && record.outline)?.outline;
    return outline && Array.isArray(outline.rows) ? outline : null;
  } catch {
    return null;
  }
}

/** 🗂️ The outline carried directly by a retained scene. */
export function selectionOutlineV1(json: string | undefined): CanvasOutlineV1 | null {
  if (!json) return null;
  try {
    const outline = JSON.parse(json) as CanvasOutlineV1 | null;
    return validSelectionOutlineV1(outline) ? outline : null;
  } catch {
    return null;
  }
}

/** 🧭️ The row the keyboard stands on: the held one while it is still shown, else the first selected, else the first. */
export function canvasOutlineActiveV1(outline: CanvasOutlineV1, activeId: string | null): string | null {
  if (activeId !== null && outline.rows.some((row) => row.id === activeId)) return activeId;
  return (outline.rows.find((row) => row.selected) ?? outline.rows[0])?.id ?? null;
}

function outlinePageStep(outline: CanvasOutlineV1, earlier: boolean): CanvasOutlineStepV1 | null {
  const activeId = earlier ? outline.before : outline.after;
  const page = earlier ? Math.max(outline.offset - outline.page.step, 0) : outline.offset + outline.page.step;
  if (!activeId || !Number.isInteger(outline.page.step) || outline.page.step <= 0 || page === outline.offset || page >= outline.total) return null;
  return { activeId, page, select: null, leave: false, handled: true };
}

/** ⌨️ What one key does in the outline, `null` for keys it leaves alone. Moving past the shown window pages it, leaving the selection as it is. */
export function canvasOutlineStepV1(outline: CanvasOutlineV1, activeId: string | null, key: string, shiftKey: boolean): CanvasOutlineStepV1 | null {
  const active = canvasOutlineActiveV1(outline, activeId);
  if (active === null) return null;
  const at = outline.rows.findIndex((row) => row.id === active);
  const move = (id: string): CanvasOutlineStepV1 => ({ activeId: id, select: null, page: null, leave: false, handled: true });
  if (key === "ArrowDown") return at + 1 < outline.rows.length ? move(outline.rows[at + 1]!.id) : outlinePageStep(outline, false) ?? move(active);
  if (key === "ArrowUp") return at > 0 ? move(outline.rows[at - 1]!.id) : outlinePageStep(outline, true) ?? move(active);
  if ((key === "PageUp" || key === "PageDown") && outline.total > outline.rows.length) return outlinePageStep(outline, key === "PageUp") ?? move(active);
  if (key === "Home") return move(outline.rows[0]!.id);
  if (key === "End") return move(outline.rows[outline.rows.length - 1]!.id);
  if (key === " ") return { activeId: active, select: { id: active, merge: "invertive" }, page: null, leave: false, handled: true };
  if (key === "Enter") return { activeId: active, select: { id: active, merge: "replace" }, page: null, leave: true, handled: true };
  if (key === "Escape") return { activeId: active, select: null, page: null, leave: true, handled: true };
  if (key === "ContextMenu" || (shiftKey && key === "F10")) return outline.rows[at]!.selected ? { activeId: active, select: null, page: null, leave: false, handled: false } : { activeId: active, select: { id: active, merge: "replace" }, page: null, leave: false, handled: true };
  return null;
}

/** 📨️ The framework selection action of one outline pick. */
export function canvasOutlineSelectArgsV1(outline: CanvasOutlineV1, select: NonNullable<CanvasOutlineStepV1["select"]>): { readonly domainId: string; readonly targets: string; readonly merge: string; readonly method: "pick" } {
  return { domainId: outline.domainId, targets: JSON.stringify([{ granularity: outline.granularity, id: select.id }]), merge: select.merge, method: "pick" };
}

/** 📄️ The authored command or ephemeral selection setting that moves the outline to `offset`. */
export function selectionOutlinePageActionV1(outline: CanvasOutlineV1, offset: number): { readonly action: string; readonly args: Record<string, unknown> } {
  const { page } = outline;
  if (page.action !== undefined) return { action: page.action, args: { offset, anchor: page.anchor } };
  const targets = [...page.keep, `outline:${offset}:${page.anchor}`].map((id) => ({ granularity: page.granularity, id }));
  return { action: "interactionSelect", args: { domainId: page.domainId, targets: JSON.stringify(targets), merge: "replace", method: "pick" } };
}

type SelectionOutlineActionsV1 = Readonly<{ onAction(action: string, args: Record<string, unknown>): void | Promise<unknown>; onLeave(): void }>;

/** ♿️ The common selection outline with a visible focus panel and a live announcement. */
export function SelectionOutlineV1({ outline, onAction, onLeave }: SelectionOutlineActionsV1 & { readonly outline: CanvasOutlineV1 | null }) {
  return outline?.rows.length ? <SelectionOutlinePanelV1 outline={outline} onAction={onAction} onLeave={onLeave} /> : null;
}

function SelectionOutlinePanelV1({ outline, onAction, onLeave }: SelectionOutlineActionsV1 & { readonly outline: CanvasOutlineV1 }) {
  const [held, setHeld] = useState<string | null>(null);
  const [focused, setFocused] = useState(false);
  const id = useId();
  const list = useRef<HTMLUListElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const menuFor = useRef<string | null>(null);
  const active = canvasOutlineActiveV1(outline, held);
  const activeIndex = outline.rows.findIndex((row) => row.id === active);
  const activeElementId = activeIndex >= 0 ? `${id}-${outline.offset + activeIndex}` : undefined;
  useEffect(() => {
    if (focused && activeElementId) list.current?.ownerDocument.getElementById(activeElementId)?.scrollIntoView?.({ block: "nearest" });
  }, [focused, activeElementId]);
  const menuReady = outline.rows.some((row) => row.id === menuFor.current && row.selected);
  useEffect(() => {
    if (!menuReady) return;
    menuFor.current = null;
    const element = list.current;
    if (element && element.ownerDocument.activeElement === element) element.dispatchEvent(new KeyboardEvent("keydown", { key: "ContextMenu", bubbles: true }));
  }, [menuReady]);
  const earlier = outlinePageStep(outline, true), later = outlinePageStep(outline, false);
  const hasPager = Boolean(outline.page.earlier && outline.page.later && (earlier || later));
  const panelPosition = "absolute top-single left-single z-40";
  const closedClass = hasPager ? panelPosition : "sr-only";
  const applyStep = (step: CanvasOutlineStepV1) => {
    setHeld(step.activeId);
    if (step.select) void onAction("interactionSelect", canvasOutlineSelectArgsV1(outline, step.select));
    if (step.page !== null) {
      const { action, args } = selectionOutlinePageActionV1(outline, step.page);
      void onAction(action, args);
    }
    if (step.leave) onLeave();
  };
  const takePage = (step: CanvasOutlineStepV1 | null) => {
    if (!step) return;
    menuFor.current = null;
    list.current?.focus({ preventScroll: true });
    applyStep(step);
  };
  const onKeyDown = (event: KeyboardEvent<HTMLUListElement>) => {
    const step = canvasOutlineStepV1(outline, active, event.key, event.shiftKey);
    if (!step) return;
    if (step.handled) {
      event.preventDefault();
      event.stopPropagation();
    }
    menuFor.current = step.select && (event.key === "ContextMenu" || event.key === "F10") ? step.activeId : null;
    applyStep(step);
  };
  return (
    <div
      data-canvas-outline=""
      className={focused ? `${panelPosition} flex max-h-[60%] max-w-[24rem] flex-col overflow-hidden border bg-background p-single text-xs shadow` : closedClass}
      onFocus={(event) => { if (event.nativeEvent.target !== trigger.current) setFocused(true); }}
      onBlur={(event) => {
        if (event.nativeEvent.target === list.current) menuFor.current = null;
        if (!event.currentTarget.contains(event.relatedTarget)) setFocused(false);
      }}
      onPointerDown={(event) => event.stopPropagation()}
      onPointerMove={(event) => event.stopPropagation()}
      onPointerUp={(event) => event.stopPropagation()}
      onDoubleClick={(event) => event.stopPropagation()}
      onWheel={(event) => event.stopPropagation()}
    >
      <ul
        ref={list}
        id={id}
        role="listbox"
        aria-multiselectable="true"
        aria-label={outline.label}
        aria-describedby={`${id}-hint`}
        aria-keyshortcuts={earlier || later ? "PageUp PageDown" : undefined}
        aria-activedescendant={activeElementId}
        tabIndex={0}
        className={focused ? "min-h-0 overflow-auto overscroll-contain -outline-offset-2 focus-visible:outline-2 focus-visible:outline-solid" : "sr-only"}
        onKeyDown={onKeyDown}
      >
        {outline.rows.map((row, index) => (
          <li
            key={row.id}
            id={`${id}-${outline.offset + index}`}
            role="option"
            data-outline-target={row.id}
            aria-selected={row.selected}
            aria-posinset={outline.offset + index + 1}
            aria-setsize={outline.total}
            data-active={row.id === active || undefined}
            className="cursor-pointer px-single aria-selected:underline data-[active]:outline-1 data-[active]:outline-solid"
            onClick={() => {
              setHeld(row.id);
              void onAction("interactionSelect", canvasOutlineSelectArgsV1(outline, { id: row.id, merge: "replace" }));
            }}
          >
            {row.selected ? "✓ " : ""}
            {row.label}
          </li>
        ))}
      </ul>
      {focused && hasPager ? (
        <div className="flex shrink-0 flex-wrap gap-single py-single">
          <button type="button" aria-controls={id} disabled={!earlier} onClick={() => takePage(earlier)} className="border px-single disabled:opacity-50">{outline.page.earlier}</button>
          <button type="button" aria-controls={id} disabled={!later} onClick={() => takePage(later)} className="border px-single disabled:opacity-50">{outline.page.later}</button>
        </div>
      ) : null}
      <p id={`${id}-hint`} className={focused ? "shrink-0 text-muted-foreground" : "sr-only"}>
        {outline.hint}
      </p>
      <span role="status" aria-live="polite" className="sr-only">
        {outline.summary}
      </span>
      {!focused && hasPager ? (
        <button ref={trigger} type="button" aria-controls={id} aria-expanded={false} onClick={() => list.current?.focus({ preventScroll: true })} className="border bg-background px-single py-single text-xs shadow">
          {outline.label}
        </button>
      ) : null}
    </div>
  );
}
