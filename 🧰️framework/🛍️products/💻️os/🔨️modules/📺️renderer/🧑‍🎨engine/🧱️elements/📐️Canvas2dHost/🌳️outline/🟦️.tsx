/** 🌳️ The accessible outline of a canvas: the app's localized `outline` on its meta layer as a multi-select listbox, with live announcements. */
import { canvas2dLayerRecords } from "@semio-tech/framework";
import { useEffect, useId, useMemo, useRef, useState, type KeyboardEvent } from "../../⚛️react-port/🟦️.ts";

export type CanvasOutlineRowV1 = { readonly id: string; readonly label: string; readonly selected: boolean };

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
  readonly page: { readonly domainId: string; readonly granularity: string; readonly keep: readonly string[]; readonly anchor: string; readonly step: number };
};

export type CanvasOutlineStepV1 = {
  readonly activeId: string;
  readonly select: { readonly id: string; readonly merge: "replace" | "invertive" } | null;
  readonly page: number | null;
  readonly leave: boolean;
  readonly handled: boolean;
};

function validSelectionOutlineV1(outline: CanvasOutlineV1 | null | undefined): outline is CanvasOutlineV1 {
  if (!outline || !outline.page) return false;
  const { page, rows, before, after, offset, total } = outline;
  return [outline.label, outline.hint, outline.summary, outline.domainId, outline.granularity, page.domainId, page.granularity, page.anchor].every((value) => typeof value === "string")
    && Number.isInteger(offset) && offset >= 0 && Number.isInteger(total) && total >= 0
    && (before === null || typeof before === "string") && (after === null || typeof after === "string")
    && Number.isFinite(page.step) && Array.isArray(page.keep) && page.keep.every((id) => typeof id === "string")
    && Array.isArray(rows) && rows.every((row) => row && typeof row.id === "string" && typeof row.label === "string" && typeof row.selected === "boolean");
}

/** 🔎️ The outline the app declared, `null` when its meta layer carries none. */
export function canvasOutlineV1(layersJson: string | undefined): CanvasOutlineV1 | null {
  if (!layersJson) return null;
  try {
    const records = canvas2dLayerRecords(layersJson) as readonly { readonly role?: string; readonly outline?: CanvasOutlineV1 }[];
    const outline = records.find((record) => record.role === "meta" && record.outline)?.outline;
    return validSelectionOutlineV1(outline) ? outline : null;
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

/** ⌨️ What one key does in the outline, `null` for keys it leaves alone. Moving past the shown window pages it, leaving the selection as it is. */
export function canvasOutlineStepV1(outline: CanvasOutlineV1, activeId: string | null, key: string, shiftKey: boolean): CanvasOutlineStepV1 | null {
  const active = canvasOutlineActiveV1(outline, activeId);
  if (active === null) return null;
  const at = outline.rows.findIndex((row) => row.id === active);
  const move = (id: string): CanvasOutlineStepV1 => ({ activeId: id, select: null, page: null, leave: false, handled: true });
  const past = (id: string, offset: number): CanvasOutlineStepV1 => ({ activeId: id, select: null, page: offset, leave: false, handled: true });
  if (key === "ArrowDown") return at + 1 < outline.rows.length ? move(outline.rows[at + 1]!.id) : outline.after !== null ? past(outline.after, outline.offset + outline.page.step) : move(active);
  if (key === "ArrowUp") return at > 0 ? move(outline.rows[at - 1]!.id) : outline.before !== null ? past(outline.before, Math.max(outline.offset - outline.page.step, 0)) : move(active);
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

/** 📄️ The ephemeral setting that moves the shown window to `offset`; the selection stays. */
export function canvasOutlinePageArgsV1(outline: CanvasOutlineV1, offset: number): { readonly domainId: string; readonly targets: string; readonly merge: string; readonly method: "pick" } {
  const targets = [...outline.page.keep, `outline:${offset}:${outline.page.anchor}`].map((id) => ({ granularity: outline.page.granularity, id }));
  return { domainId: outline.page.domainId, targets: JSON.stringify(targets), merge: "replace", method: "pick" };
}

type SelectionOutlineActionsV1 = Readonly<{ onSelect(args: ReturnType<typeof canvasOutlineSelectArgsV1>): void | Promise<unknown>; onLeave(): void }>;

/** 🧩️ Adapts the Canvas2d meta lane to the shared selection outline. */
export function CanvasOutlineV1({ layersJson, ...actions }: SelectionOutlineActionsV1 & { readonly layersJson: string | undefined }) {
  const outline = useMemo(() => canvasOutlineV1(layersJson), [layersJson]);
  return <SelectionOutlineV1 outline={outline} {...actions} />;
}

/** ♿️ The common selection outline with a visible focus panel and a live announcement. */
export function SelectionOutlineV1({ outline, onSelect, onLeave }: SelectionOutlineActionsV1 & { readonly outline: CanvasOutlineV1 | null }) {
  const [held, setHeld] = useState<string | null>(null);
  const [focused, setFocused] = useState(false);
  const id = useId();
  const list = useRef<HTMLUListElement>(null);
  const menuFor = useRef<string | null>(null);
  const active = outline ? canvasOutlineActiveV1(outline, held) : null;
  const activeIndex = outline ? outline.rows.findIndex((row) => row.id === active) : -1;
  useEffect(() => {
    if (focused && activeIndex >= 0) document.getElementById(`${id}-${activeIndex}`)?.scrollIntoView?.({ block: "nearest" });
  }, [focused, activeIndex, id]);
  const menuReady = outline?.rows.some((row) => row.id === menuFor.current && row.selected) === true;
  useEffect(() => {
    if (!menuReady) return;
    menuFor.current = null;
    list.current?.dispatchEvent(new KeyboardEvent("keydown", { key: "ContextMenu", bubbles: true }));
  }, [menuReady]);
  if (!outline || active === null) return null;
  const onKeyDown = (event: KeyboardEvent<HTMLUListElement>) => {
    const step = canvasOutlineStepV1(outline, active, event.key, event.shiftKey);
    if (!step) return;
    if (step.handled) {
      event.preventDefault();
      event.stopPropagation();
    }
    setHeld(step.activeId);
    if (step.select && (event.key === "ContextMenu" || event.key === "F10")) menuFor.current = step.activeId;
    if (step.select) void onSelect(canvasOutlineSelectArgsV1(outline, step.select));
    if (step.page !== null) void onSelect(canvasOutlinePageArgsV1(outline, step.page));
    if (step.leave) onLeave();
  };
  return (
    <div
      data-canvas-outline=""
      className={focused ? "absolute top-single left-single z-40 max-h-[60%] max-w-[24rem] overflow-auto border bg-background p-single text-xs shadow" : "sr-only"}
      onPointerDown={(event) => event.stopPropagation()}
      onPointerMove={(event) => event.stopPropagation()}
      onPointerUp={(event) => event.stopPropagation()}
      onDoubleClick={(event) => event.stopPropagation()}
    >
      <ul
        ref={list}
        id={id}
        role="listbox"
        aria-multiselectable="true"
        aria-label={outline.label}
        aria-describedby={`${id}-hint`}
        aria-activedescendant={activeIndex >= 0 ? `${id}-${activeIndex}` : undefined}
        tabIndex={0}
        className="outline-offset-2 focus-visible:outline-2 focus-visible:outline-solid"
        onFocus={() => setFocused(true)}
        onBlur={() => setFocused(false)}
        onKeyDown={onKeyDown}
      >
        {outline.rows.map((row, index) => (
          <li
            key={row.id}
            id={`${id}-${index}`}
            role="option"
            data-outline-target={row.id}
            aria-selected={row.selected}
            aria-posinset={outline.offset + index + 1}
            aria-setsize={outline.total}
            data-active={row.id === active || undefined}
            className="cursor-pointer px-single aria-selected:underline data-[active]:outline-1 data-[active]:outline-solid"
            onClick={() => {
              setHeld(row.id);
              void onSelect(canvasOutlineSelectArgsV1(outline, { id: row.id, merge: "replace" }));
            }}
          >
            {row.selected ? "✓ " : ""}
            {row.label}
          </li>
        ))}
      </ul>
      <p id={`${id}-hint`} className="text-muted-foreground">
        {outline.hint}
      </p>
      <span role="status" aria-live="polite" className="sr-only">
        {outline.summary}
      </span>
    </div>
  );
}
