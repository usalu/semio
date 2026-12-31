import { editorMenuKey } from "../../⌨️editor-input/menu.ts";
/** 🌳️ The accessible selection outline of a scene as a multi-select listbox, with live announcements. */
import { SharedBorderRow, useTranslation, windowChromeScrollClearanceVar } from "@semio-tech/ui-react";
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { canvas2dLayerRecords } from "@semio-tech/framework";
import { useEffect, useId, useRef, useState, type KeyboardEvent } from "../../⚛️react-port/🟦️.ts";

export type CanvasOutlineRowV1 = { readonly id: string; readonly label: string; readonly selected: boolean };
export type CanvasMixedOutlineRowV1 = CanvasOutlineRowV1 & { readonly granularity: string };
type OutlinePageRouteV1 =
  | { readonly action: string; readonly domainId?: never; readonly granularity?: never; readonly keep?: never }
  | { readonly action?: never; readonly domainId: string; readonly granularity: string; readonly keep: readonly string[] };

export type CanvasOutlineV1 = {
  readonly label: string;
  readonly hint: string;
  readonly domainId: string;
  readonly total: number;
  readonly offset: number;
  readonly before: string | null;
  readonly after: string | null;
  readonly summary: string;
  readonly page: OutlinePageRouteV1 & { readonly anchor: string; readonly step: number; readonly earlier?: string; readonly later?: string };
} & (
  | { readonly mode?: "homogeneous"; readonly granularity: string; readonly rows: readonly CanvasOutlineRowV1[] }
  | { readonly mode: "mixed"; readonly granularity?: never; readonly rows: readonly CanvasMixedOutlineRowV1[] }
);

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
  const mixed = outline.mode === "mixed";
  const validMode = mixed ? outline.granularity === undefined : (outline.mode === undefined || outline.mode === "homogeneous") && typeof outline.granularity === "string" && outline.granularity.length > 0;
  const ids = new Set<string>();
  return validRoute && validMode
    && [outline.label, outline.hint, outline.summary, outline.domainId, page.anchor].every((value) => typeof value === "string")
    && Number.isInteger(offset) && offset >= 0 && Number.isInteger(total) && total >= 0
    && (before === null || typeof before === "string") && (after === null || typeof after === "string")
    && Number.isFinite(page.step)
    && [page.earlier, page.later].every((label) => label === undefined || (typeof label === "string" && label.length > 0))
    && Array.isArray(rows) && rows.every((row) => {
      if (!row || typeof row.id !== "string" || row.id.length === 0 || ids.has(row.id) || typeof row.label !== "string" || typeof row.selected !== "boolean") return false;
      ids.add(row.id);
      const granularity = (row as CanvasOutlineRowV1 & { readonly granularity?: unknown }).granularity;
      return mixed ? typeof granularity === "string" && granularity.length > 0 : granularity === undefined;
    });
}

/** 🔎️ The outline the app declared on its meta layer, `null` when it carries none. */
export function canvasOutlineV1(layersJson: string | undefined): CanvasOutlineV1 | null {
  if (!layersJson) return null;
  try {
    const records = canvas2dLayerRecords(layersJson) as readonly { readonly role?: string; readonly outline?: CanvasOutlineV1 }[];
    const outline = records.find((record) => record.role === "meta" && record.outline)?.outline;
    return outline && Array.isArray(outline.rows) && (outline.mode !== "mixed" || validSelectionOutlineV1(outline)) ? outline : null;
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
  if (editorMenuKey({ key, shiftKey })) return outline.rows[at]!.selected ? { activeId: active, select: null, page: null, leave: false, handled: false } : { activeId: active, select: { id: active, merge: "replace" }, page: null, leave: false, handled: true };
  return null;
}

/** 📨️ The framework selection action of one outline pick. */
export function canvasOutlineSelectArgsV1(outline: CanvasOutlineV1, select: NonNullable<CanvasOutlineStepV1["select"]>): { readonly domainId: string; readonly targets: string; readonly merge: string; readonly method: "pick" } | null {
  if (!validSelectionOutlineV1(outline)) return null;
  const row = outline.rows.find((entry) => entry.id === select.id);
  if (!row) return null;
  const granularity = outline.mode === "mixed" ? (row as CanvasMixedOutlineRowV1).granularity : outline.granularity;
  if (typeof granularity !== "string" || granularity.length === 0) return null;
  return { domainId: outline.domainId, targets: JSON.stringify([{ granularity, id: row.id }]), merge: select.merge, method: "pick" };
}

/** 📄️ The authored command or ephemeral selection setting that moves the outline to `offset`. */
export function selectionOutlinePageActionV1(outline: CanvasOutlineV1, offset: number): { readonly action: string; readonly args: Record<string, unknown> } {
  const { page } = outline;
  if (page.action !== undefined) return { action: page.action, args: { offset, anchor: page.anchor } };
  const targets = [...page.keep, `outline:${offset}:${page.anchor}`].map((id) => ({ granularity: page.granularity, id }));
  return { action: "interactionSelect", args: { domainId: page.domainId, targets: JSON.stringify(targets), merge: "replace", method: "pick" } };
}

type OutlineSearch = { readonly query: string; readonly time: number; readonly anchor: string; readonly offset: number };

type OutlinePageFocus = { readonly anchor: string; readonly offset: number; readonly id: string; readonly pending: boolean };

const OUTLINE_SEARCH_PAUSE_MS = 700;

function outlineSearchText(text: string, locale: string): string {
  const lower = locale ? text.toLocaleLowerCase(locale) : text.toLowerCase();
  return lower.normalize("NFD").replace(/\p{M}/gu, "");
}

function outlineSearchTarget(outline: CanvasOutlineV1, active: string | null, query: string, includeActive: boolean, locale: string): string | null {
  const { rows } = outline;
  const current = rows.findIndex((row) => row.id === active);
  const start = current < 0 ? 0 : current + (includeActive ? 0 : 1);
  for (let distance = 0; distance < rows.length; distance++) {
    const row = rows[(start + distance) % rows.length]!;
    if (outlineSearchText(row.label.trimStart(), locale).startsWith(query)) return row.id;
  }
  return null;
}

type SelectionOutlineActionsV1 = Readonly<{ onAction(action: string, args: Record<string, unknown>): void | Promise<unknown>; onLeave(): void }>;

/** ♿️ The common selection outline with a visible focus panel and a live announcement. */
export function SelectionOutlineV1({ outline, onAction, onLeave }: SelectionOutlineActionsV1 & { readonly outline: CanvasOutlineV1 | null }) {
  return outline?.rows.length ? <SelectionOutlinePanelV1 outline={outline} onAction={onAction} onLeave={onLeave} /> : null;
}

function SelectionOutlinePanelV1({ outline, onAction, onLeave }: SelectionOutlineActionsV1 & { readonly outline: CanvasOutlineV1 }) {
  const [held, setHeld] = useState<string | null>(null);
  const [focused, setFocused] = useState(false);
  const [multiple, setMultiple] = useState(false);
  const locale = useTranslation().i18n.language ?? "";
  const id = useId();
  const list = useRef<HTMLUListElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const menuFor = useRef<string | null>(null);
  const search = useRef<OutlineSearch | null>(null);
  const activePaging = useRef<OutlinePageFocus | null>(null);
  const [pageFocus, setPageFocus] = useState<OutlinePageFocus | null>(null);
  const paging = pageFocus?.pending === true;
  const pageTarget = pageFocus && pageFocus.anchor === outline.page.anchor && pageFocus.offset === outline.offset ? pageFocus.id : held;
  const active = canvasOutlineActiveV1(outline, pageTarget);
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
  const canOpen = outline.mode === "mixed" || hasPager || outline.rows.length > 1;
  const panelPosition = "absolute left-0 z-40 max-w-[min(100%,24rem)] bg-background text-xs";
  const closedClass = canOpen ? panelPosition : "sr-only";
  const applyStep = (step: CanvasOutlineStepV1) => {
    search.current = null;
    if (activePaging.current) {
      if (step.leave && !step.select) onLeave();
      return;
    }
    if (step.page !== null) {
      const { action, args } = selectionOutlinePageActionV1(outline, step.page);
      const target = { anchor: outline.page.anchor, offset: step.page, id: step.activeId, pending: true };
      const request = onAction(action, args);
      if (!request || typeof request.then !== "function") {
        setPageFocus({ ...target, pending: false });
        return;
      }
      activePaging.current = target;
      setPageFocus(target);
      const finish = (accepted: boolean) => {
        if (activePaging.current !== target) return;
        activePaging.current = null;
        setPageFocus(accepted ? { ...target, pending: false } : null);
      };
      void request.then(() => finish(true), () => finish(false));
      return;
    }
    setPageFocus(null);
    setHeld(step.activeId);
    if (step.select) {
      const args = canvasOutlineSelectArgsV1(outline, step.select);
      if (args) void onAction("interactionSelect", args);
    }
    if (step.leave) onLeave();
  };
  const takePage = (step: CanvasOutlineStepV1 | null) => {
    if (!step) return;
    menuFor.current = null;
    list.current?.focus({ preventScroll: true });
    applyStep(step);
  };
  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    if (event.nativeEvent.isComposing || event.key === "Process") return;
    const menu = editorMenuKey(event);
    if (!menu && editorMenuKey({ key: event.key, shiftKey: event.shiftKey })) return;
    const step = canvasOutlineStepV1(outline, active, event.key, event.shiftKey);
    if (!step) {
      const shortcut = event.metaKey || ((event.ctrlKey || event.altKey) && !event.getModifierState("AltGraph"));
      if (shortcut || !/^[^\p{C}\s]$/u.test(event.key)) return;
      event.preventDefault();
      event.stopPropagation();
      if (activePaging.current) return;
      const key = outlineSearchText(event.key, locale);
      if (!key) return;
      const previous = search.current;
      const recent = previous && previous.anchor === outline.page.anchor && previous.offset === outline.offset
        && event.timeStamp - previous.time < OUTLINE_SEARCH_PAUSE_MS ? previous.query : "";
      const extend = recent.length > 0 && recent !== key;
      const query = extend ? recent + key : key;
      search.current = { query, time: event.timeStamp, anchor: outline.page.anchor, offset: outline.offset };
      const target = outlineSearchTarget(outline, active, query, extend, locale);
      if (target !== null) {
        setPageFocus(null);
        setHeld(target);
      }
      menuFor.current = null;
      return;
    }
    if (step.handled || activePaging.current) {
      event.preventDefault();
      event.stopPropagation();
    }
    menuFor.current = !activePaging.current && step.select && menu ? step.activeId : null;
    applyStep(step);
  };
  return (
    <SharedBorderRow
      data-canvas-outline=""
      orientation={focused ? "vertical" : "horizontal"}
      framed={focused || canOpen}
      style={focused || canOpen ? { top: `var(${windowChromeScrollClearanceVar}, 0px)` } : undefined}
      className={focused ? `${panelPosition} max-h-[60%] overflow-hidden` : closedClass}
      onFocus={(event) => { if (event.nativeEvent.target !== trigger.current) setFocused(true); }}
      onBlur={(event) => {
        if (event.nativeEvent.target === list.current) {
          menuFor.current = null;
          search.current = null;
        }
        if (!event.currentTarget.contains(event.relatedTarget)) setFocused(false);
      }}
      onPointerDown={(event) => event.stopPropagation()}
      onPointerMove={(event) => event.stopPropagation()}
      onPointerUp={(event) => event.stopPropagation()}
      onDoubleClick={(event) => event.stopPropagation()}
      onWheel={(event) => event.stopPropagation()}
    >
      <SharedBorderRow
        as="ul"
        framed={false}
        orientation="vertical"
        data-shared-border-cell=""
        ref={list}
        id={id}
        role="listbox"
        aria-multiselectable="true"
        aria-busy={paging || undefined}
        aria-label={outline.label}
        aria-describedby={`${id}-hint`}
        aria-keyshortcuts={earlier || later ? "PageUp PageDown" : undefined}
        aria-activedescendant={activeElementId}
        tabIndex={0}
        className={focused ? "m-0 min-h-0 list-none overflow-y-auto overscroll-contain p-0 [overflow-wrap:anywhere] -outline-offset-2 focus-visible:outline-2 focus-visible:outline-solid" : "sr-only"}
        onKeyDown={onKeyDown}
      >
        {outline.rows.map((row, index) => (
          <li
            key={row.id}
            id={`${id}-${outline.offset + index}`}
            role="option"
            data-outline-target={row.id}
            data-shared-border-cell=""
            aria-selected={row.selected}
            aria-posinset={outline.offset + index + 1}
            aria-setsize={outline.total}
            data-active={row.id === active || undefined}
            className="min-h-medium shrink-0 cursor-pointer px-single py-1 pointer-coarse:min-h-11 aria-selected:underline data-[active]:outline-1 data-[active]:outline-solid"
            onPointerDown={() => list.current?.focus({ preventScroll: true })}
            onClick={() => {
              list.current?.focus({ preventScroll: true });
              if (activePaging.current) return;
              search.current = null;
              setPageFocus(null);
              setHeld(row.id);
              const args = canvasOutlineSelectArgsV1(outline, { id: row.id, merge: multiple ? "invertive" : "replace" });
              if (args) void onAction("interactionSelect", args);
            }}
          >
            {row.selected ? "✓ " : ""}
            {row.label}
          </li>
        ))}
      </SharedBorderRow>
      {focused && canOpen ? (
        <SharedBorderRow framed={false} data-shared-border-cell="" wrap className="shrink-0">
          <button type="button" aria-controls={id} aria-pressed={multiple} onClick={() => setMultiple(value => !value)} data-shared-border-cell="" className="min-h-medium min-w-0 flex-1 px-single py-1 hover:bg-muted aria-pressed:bg-muted pointer-coarse:min-h-11 [overflow-wrap:anywhere]">{localizedLabelTextV1({ en: "Select multiple", de: "Mehrere auswählen" }, locale)}</button>
          {hasPager ? <><button type="button" aria-controls={id} disabled={paging || !earlier} onClick={() => takePage(earlier)} data-shared-border-cell="" className="min-h-medium min-w-0 flex-1 px-single py-1 hover:bg-muted disabled:opacity-50 pointer-coarse:min-h-11 [overflow-wrap:anywhere]">{outline.page.earlier}</button>
          <button type="button" aria-controls={id} disabled={paging || !later} onClick={() => takePage(later)} data-shared-border-cell="" className="min-h-medium min-w-0 flex-1 px-single py-1 hover:bg-muted disabled:opacity-50 pointer-coarse:min-h-11 [overflow-wrap:anywhere]">{outline.page.later}</button></> : null}
        </SharedBorderRow>
      ) : null}
      {focused && outline.hint ? (
        <div data-shared-border-cell="" className="flex max-h-[3lh] min-h-0 shrink-0 flex-col text-muted-foreground">
          <SharedBorderRow orientation="vertical" framed={false} scrollable>
            <p id={`${id}-hint`} className="m-0 px-single py-1">{outline.hint}</p>
          </SharedBorderRow>
        </div>
      ) : <p id={`${id}-hint`} className="sr-only">{outline.hint}</p>}
      <span role="status" aria-live="polite" className="sr-only">
        {outline.summary}
      </span>
      {!focused && canOpen ? (
        <button ref={trigger} type="button" aria-controls={id} aria-expanded={false} onClick={() => list.current?.focus({ preventScroll: true })} data-shared-border-cell="" className="min-h-medium px-single py-single pointer-coarse:min-h-11 [overflow-wrap:anywhere]">
          {outline.label}
        </button>
      ) : null}
    </SharedBorderRow>
  );
}
