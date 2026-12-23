/** 🌳️ The accessible outline of a canvas: the app's localized `outline` on its meta layer as a multi-select listbox, with live announcements. */
import { canvas2dLayerRecords } from "@semio-tech/framework";
import { useEffect, useId, useRef, useState, type KeyboardEvent } from "../../⚛️react-port/🟦️.ts";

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

/** 🔎️ The outline the app declared, `null` when its meta layer carries none. */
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

/** ♿️ Visually hidden until it holds focus, then a panel over the canvas with a visible focus ring; never a keyboard trap. */
export function CanvasOutlineV1(props: Readonly<{ layersJson: string | undefined; onSelect(args: ReturnType<typeof canvasOutlineSelectArgsV1>): void | Promise<unknown>; onLeave(): void }>) {
  const outline = canvasOutlineV1(props.layersJson);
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
  if (!outline) return null;
  const onKeyDown = (event: KeyboardEvent<HTMLUListElement>) => {
    const step = canvasOutlineStepV1(outline, active, event.key, event.shiftKey);
    if (!step) return;
    if (step.handled) {
      event.preventDefault();
      event.stopPropagation();
    }
    setHeld(step.activeId);
    if (step.select && (event.key === "ContextMenu" || event.key === "F10")) menuFor.current = step.activeId;
    if (step.select) void props.onSelect(canvasOutlineSelectArgsV1(outline, step.select));
    if (step.page !== null) void props.onSelect(canvasOutlinePageArgsV1(outline, step.page));
    if (step.leave) props.onLeave();
  };
  return (
    <div data-canvas-outline="" className={focused ? "absolute top-single left-single z-40 max-h-[60%] max-w-[24rem] overflow-auto border bg-background p-single text-xs shadow" : "sr-only"}>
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
        onPointerDown={(event) => event.stopPropagation()}
      >
        {outline.rows.map((row, index) => (
          <li
            key={row.id}
            id={`${id}-${index}`}
            role="option"
            aria-selected={row.selected}
            aria-posinset={outline.offset + index + 1}
            aria-setsize={outline.total}
            data-active={row.id === active || undefined}
            className="cursor-pointer px-single aria-selected:underline data-[active]:outline-1 data-[active]:outline-solid"
            onClick={() => {
              setHeld(row.id);
              void props.onSelect(canvasOutlineSelectArgsV1(outline, { id: row.id, merge: "replace" }));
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
