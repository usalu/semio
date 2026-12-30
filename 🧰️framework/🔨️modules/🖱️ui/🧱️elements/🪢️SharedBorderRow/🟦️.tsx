import * as React from "react";
import { useOverflowTabStop, useScrollFocus } from "../📜️Scrollable/focus.ts";
import { SurfaceScope, surfaceFillClass, surfaceLevelAbove, useLevel, type Level } from "../🌈️Surface/🟦️.tsx";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { sharedBorderlessBoxProps, useSharedBorderBox, useSharedBorderFrameRef } from "../🗂️WindowChrome/shared-border.ts";

/** 🪢️ Direction in which the cells of a {@link SharedBorderRow} follow each other. */
export type SharedBorderRowOrientation = "horizontal" | "vertical";

/** 🪢️ A physical side of a framed {@link SharedBorderRow}. */
export type SharedBorderRowEdge = "top" | "right" | "bottom" | "left";

/** 🪢️ Colour tone of a {@link SharedBorderRow} or cell: `destructive` paints the destructive border and surface and takes part in seam priority like any other state. */
export type SharedBorderRowTone = "default" | "destructive";

/** 🪢️ Native element a row or cell renders as: lists use `ul`/`ol` with `li` items. */
export type SharedBorderRowElement = "div" | "span" | "ul" | "ol" | "li" | "section" | "nav" | "form" | "fieldset" | "dl" | "header" | "aside" | "footer";

/** 🪢️ Props of {@link SharedBorderRow}. `framed={false}` makes the row a group only: an enclosing owner (a card, a window) paints the outer edges. `as` picks the element (`ul` for lists); `ref` is forwarded to it. */
export interface SharedBorderRowProps extends Omit<React.ComponentProps<"div">, "ref"> {
  readonly overlay?: "chip" | "dialog" | "menu";
  readonly wrap?: boolean;
  readonly scrollable?: boolean | { readonly frameClassName: string; readonly frameStyle?: React.CSSProperties; readonly frameData?: Readonly<Record<`data-${string}`, string | undefined>> };
  readonly as?: SharedBorderRowElement;
  readonly ref?: React.Ref<HTMLElement>;
  readonly orientation?: SharedBorderRowOrientation;
  readonly framed?: boolean;
  readonly edges?: readonly SharedBorderRowEdge[];
  readonly tone?: SharedBorderRowTone;
}

const allEdges: readonly SharedBorderRowEdge[] = ["top", "right", "bottom", "left"];

/** 🧮️ Where one cell sits in a wrapped row: `end` closes its line (no divider to a next cell), `last` lies on the final line (no divider to a line below). */
export interface SharedBorderWrapPlacement {
  readonly end: boolean;
  readonly last: boolean;
}

/**
 * 🧮️ Pure line classification of a wrapped row: `tops` are the block offsets of the cells in document order; cells whose offsets differ by at most `tolerance` share a line.
 *
 * @see ./wrap.cases.json language-agnostic cases
 */
export function sharedBorderWrapPlacements(tops: readonly number[], tolerance = 1): readonly SharedBorderWrapPlacement[] {
  const bottom = Math.max(...tops);
  return tops.map((top, index) => ({ end: index === tops.length - 1 || Math.abs(tops[index + 1]! - top) > tolerance, last: Math.abs(bottom - top) <= tolerance }));
}

const wrapCellSelector = ":scope > :is(.shared-border-cell, [data-shared-border-cell], [data-shared-border-frame])";

interface WrapRow {
  readonly measure: () => () => void;
}

const wrapPending = new Set<WrapRow>();
const wrapRows = new WeakMap<Element, Set<WrapRow>>();
let wrapScheduled = false;
let wrapResize: ResizeObserver | undefined;

/** 🌊️ Measures every pending wrapped row first and writes the tags of all of them after, so a page of rows costs one layout instead of one per row: a write between two rows' reads would invalidate the layout the next row's read must rebuild. */
function flushWrapRows(): void {
  wrapScheduled = false;
  const rows = [...wrapPending];
  wrapPending.clear();
  for (const write of rows.map(row => row.measure())) write();
}

function scheduleWrapRow(row: WrapRow): void {
  wrapPending.add(row);
  if (wrapScheduled) return;
  wrapScheduled = true;
  queueMicrotask(flushWrapRows);
}

function wrapObserver(): ResizeObserver | undefined {
  if (typeof ResizeObserver === "undefined") return undefined;
  return (wrapResize ??= new ResizeObserver(entries => {
    for (const entry of entries) {
      for (const row of wrapRows.get(entry.target) ?? []) wrapPending.add(row);
    }
    flushWrapRows();
  }));
}

function watchWrapSize(element: Element, owner: WrapRow): void {
  let owners = wrapRows.get(element);
  if (!owners) {
    owners = new Set();
    wrapRows.set(element, owners);
    wrapObserver()?.observe(element);
  }
  owners.add(owner);
}

function releaseWrapSize(element: Element, owner: WrapRow): void {
  const owners = wrapRows.get(element);
  if (!owners?.delete(owner) || owners.size) return;
  wrapRows.delete(element);
  wrapResize?.unobserve(element);
}

/**
 * 🧮️ Keeps `data-wrap-end` / `data-wrap-last` on the cells of a wrapped row current while it resizes or its cells change, so wrapped cells share one hairline across lines instead of drawing doubled edges at the frame.
 * `row` holds the wrapping element; the hook is inactive (and leaves no attributes) while `enabled` is false. All rows share one observer and flush together: every row reads its cells' lines before any row writes a tag.
 */
export function useSharedBorderWrap(row: React.RefObject<HTMLElement | null>, enabled: boolean, tag?: SharedBorderRowElement): void {
  React.useLayoutEffect(() => {
    const element = row.current;
    if (!element || !enabled) return;
    let cells = new Set<HTMLElement>();
    const owner: WrapRow = {
      measure: () => {
        const next = new Set(element.querySelectorAll<HTMLElement>(wrapCellSelector));
        const removed = [...cells].filter(cell => !next.has(cell));
        for (const cell of removed) releaseWrapSize(cell, owner);
        for (const cell of next) if (!cells.has(cell)) watchWrapSize(cell, owner);
        cells = next;
        const rendered = element.getClientRects().length > 0;
        const visible = [...next].filter(cell => !cell.hidden && (!rendered || cell.getClientRects().length));
        const placements = sharedBorderWrapPlacements(visible.map(cell => cell.offsetTop));
        return () => {
          let index = 0;
          for (const cell of [...next, ...removed]) {
            if (cell.parentElement !== element && cell.parentElement?.hasAttribute("data-shared-border-wrap")) continue;
            const placement = cell === visible[index] ? placements[index++] : undefined;
            const end = placement?.end ?? false;
            const last = placement?.last ?? false;
            if (cell.hasAttribute("data-wrap-end") !== end) cell.toggleAttribute("data-wrap-end", end);
            if (cell.hasAttribute("data-wrap-last") !== last) cell.toggleAttribute("data-wrap-last", last);
          }
        };
      },
    };
    watchWrapSize(element, owner);
    const mutation = typeof MutationObserver === "undefined" ? null : new MutationObserver(records => {
      if (records.some(record => record.target === element || (record.type === "attributes" && record.target.parentElement === element))) scheduleWrapRow(owner);
    });
    mutation?.observe(element, { childList: true, subtree: true, attributeFilter: ["hidden"] });
    scheduleWrapRow(owner);
    return () => {
      wrapPending.delete(owner);
      releaseWrapSize(element, owner);
      for (const cell of cells) {
        releaseWrapSize(cell, owner);
        cell.removeAttribute("data-wrap-end");
        cell.removeAttribute("data-wrap-last");
      }
      mutation?.disconnect();
    };
  }, [enabled, row, tag]);
}

/**
 * 🪢️ One bordered row (or column) of cells: the replacement for ad-hoc `rounded border px-* py-*` boxes.
 *
 * The row is the only owner of its outer edges, painted by the shared-border compositor. Its direct children are cells:
 * framed controls (`Button`, `Input`, `Textarea`, `Select` trigger, `Toggle`, `ToggleGroup`, `ActionGroup`) lose their own
 * frame, share the row's edges, stretch across the row and keep one divider to their neighbour; plain content goes into a
 * {@link SharedBorderRowCell}, a label into a {@link SharedBorderRowLabel}, a native `select`/`input`/`textarea`/label pair into a
 * {@link SharedBorderRowField}. A scroller belongs INSIDE the row (in a cell), never around it: an `overflow` ancestor clips the painted edges.
 * `scrollable` keeps the frame stationary. Apply pane-relative limits to `frameClassName` and content styling to the inner group.
 * `wrap` lets a horizontal row break into lines whose cells stretch to fill each line and share one hairline across lines (see {@link useSharedBorderWrap}).
 *
 * @see ../🗂️WindowChrome/shared-border.ts `isSharedBorderCell`
 * @see ../../🎨️styling/🖌️ui/🎨️.css `data-shared-border-cells`
 */
export function SharedBorderRow({ overlay, scrollable, ...props }: SharedBorderRowProps) {
  if (scrollable) return <ScrollingRow {...props} overlay={overlay} scrollable={scrollable} />;
  return overlay ? <GlassRow {...props} overlay={overlay} /> : <RowCells {...props} />;
}

function GlassRow({ overlay, className, children, ...props }: SharedBorderRowProps & { readonly overlay: "chip" | "dialog" | "menu" }) {
  const ambient = useLevel();
  const level: Level = overlay === "chip" ? surfaceLevelAbove(ambient) : overlay;
  return (
    <RowCells {...props} className={cn(surfaceFillClass("glass"), className)} data-level={level} data-glass-chip="">
      <SurfaceScope level={level} fill="glass">{children}</SurfaceScope>
    </RowCells>
  );
}

function ScrollingRow({ as, framed, edges, tone, overlay, scrollable, orientation = "horizontal", className, ref, tabIndex, ...props }: SharedBorderRowProps) {
  const frame = typeof scrollable === "object" ? scrollable : undefined;
  const scrollAxis = props.wrap ? "vertical" : orientation;
  const viewRef = React.useRef<HTMLElement | null>(null);
  React.useImperativeHandle(ref, () => viewRef.current!, [as]);
  useScrollFocus(viewRef);
  useOverflowTabStop(viewRef, scrollAxis, tabIndex, as);
  return (
    <SharedBorderRow {...frame?.frameData} framed={framed} edges={edges} tone={tone} overlay={overlay} orientation="vertical" style={frame?.frameStyle} className={cn("min-h-0 max-h-full max-w-full", scrollAxis === "horizontal" && "shrink-0", frame?.frameClassName)}>
      <RowCells {...props} as={as} ref={viewRef} tabIndex={tabIndex} orientation={orientation} framed={false}
        data-shared-border-cell="" data-shared-border-scroll={scrollAxis}
        className={cn("min-h-0 overscroll-contain focus-visible:outline-2 focus-visible:-outline-offset-2 [&>*]:shrink-0",
          scrollAxis === "vertical" ? "overflow-y-auto [overflow-wrap:anywhere]" : "overflow-x-auto", className)} />
    </SharedBorderRow>
  );
}

function RowCells({ as: TagName = "div", orientation = "horizontal", framed = true, edges = allEdges, tone = "default", wrap = false, className, ref, children, ...props }: SharedBorderRowProps) {
  const frameRef = useSharedBorderFrameRef<HTMLElement>(ref);
  const rowRef = React.useRef<HTMLElement | null>(null);
  useSharedBorderWrap(rowRef, wrap, TagName);
  const setRef = React.useCallback((node: HTMLElement | null) => {
    rowRef.current = node;
    if (framed) return frameRef(node);
    if (typeof ref === "function") return ref(node);
    if (ref) ref.current = node;
  }, [frameRef, framed, ref]);
  const Tag = TagName as "div";
  return (
    <Tag
      ref={setRef as React.Ref<HTMLDivElement>}
      data-slot="shared-border-row"
      data-shared-border-cells=""
      data-shared-border-wrap={wrap ? "" : undefined}
      data-shared-border-frame={framed ? "" : undefined}
      data-shared-border-group={framed ? undefined : ""}
      data-shared-border-edges={framed ? edges.join(" ") : undefined}
      data-orientation={orientation}
      data-tone={tone === "default" ? undefined : tone}
      className={cn("relative flex min-w-0", orientation === "vertical" ? "flex-col items-stretch" : "items-stretch", wrap && orientation === "horizontal" && "flex-wrap", className)}
      {...props}
    >
      {children}
    </Tag>
  );
}

/** 🪢️ Props of {@link SharedBorderRowCell}: `as` picks the element (`li` inside a `ul` row), `ref` is forwarded to it. */
export interface SharedBorderRowCellProps extends Omit<React.ComponentProps<"div">, "ref"> {
  readonly as?: SharedBorderRowElement;
  readonly ref?: React.Ref<HTMLElement>;
  readonly tone?: SharedBorderRowTone;
}

/** 🪢️ Plain (non-control) content of a {@link SharedBorderRow}: a cell with the standard cell padding and a single divider to its neighbour. */
export function SharedBorderRowCell({ as: TagName = "div", tone = "default", className, ref, ...props }: SharedBorderRowCellProps) {
  const Tag = TagName as "div";
  return <Tag ref={ref as React.Ref<HTMLDivElement>} data-slot="shared-border-row-cell" data-shared-border-cell="" data-tone={tone === "default" ? undefined : tone} className={cn("flex min-w-0 items-center px-single py-1", className)} {...props} />;
}

/** 🪢️ Props of {@link SharedBorderRowLabel}: `width="fixed"` gives every label of a form the same column (`--shared-border-label-width`, default 40%), `auto` sizes to the text. */
export interface SharedBorderRowLabelProps extends Omit<React.ComponentProps<"label">, "ref"> {
  readonly width?: "fixed" | "auto";
  readonly ref?: React.Ref<HTMLLabelElement>;
}

/** 🪢️ Label cell of a {@link SharedBorderRow}: a real `<label>` in a cell so the label/control pair shares one hairline. */
export function SharedBorderRowLabel({ width = "fixed", className, children, ...props }: SharedBorderRowLabelProps) {
  return (
    <div data-slot="shared-border-row-label" data-shared-border-cell="" data-label-width={width} className={cn("flex min-w-0 items-center px-single py-1", width === "fixed" ? "w-[var(--shared-border-label-width,40%)] shrink-0" : "max-w-1/2")}>
      <label className={cn("min-w-0 hyphens-auto [overflow-wrap:anywhere] text-xs text-muted-foreground", className)} {...props}>{children}</label>
    </div>
  );
}

/** 🪢️ Props of {@link SharedBorderRowField}: a `<label>` cell with optional label text around one native control. */
export interface SharedBorderRowFieldProps extends Omit<React.ComponentProps<"label">, "ref"> {
  readonly label?: React.ReactNode;
  readonly ref?: React.Ref<HTMLLabelElement>;
}

/**
 * 🪢️ A native field cell: `<label>` wrapping label text and one native `select`, `input` (any type, incl. `color`), `textarea` or `contentEditable`
 * surface. The control loses its own box (border, radius, background) and fills the cell; the cell carries the divider.
 */
export function SharedBorderRowField({ label, className, children, ...props }: SharedBorderRowFieldProps) {
  return (
    <label data-slot="shared-border-row-field" data-shared-border-cell="" data-shared-border-field="" className={cn("flex min-w-0 flex-1 items-center gap-single px-single py-1 text-xs", className)} {...props}>
      {label === undefined ? null : <span className="shrink-0">{label}</span>}
      {children}
    </label>
  );
}

/** 💬️ A framed message and its actions. A screen reader hears the message once, politely (at once with `alert`), and
 * finds the actions in a group of that name. The polite region is filled after it is mounted, since a region that arrives
 * already filled goes unannounced. */
export function SharedBorderPrompt({ message, alert = false, children }: { readonly message: React.ReactNode; readonly alert?: boolean; readonly children?: React.ReactNode }) {
  const id = React.useId();
  const [said, setSaid] = React.useState(alert);
  React.useEffect(() => setSaid(true), []);
  const row = <SharedBorderRow orientation="vertical" className="max-w-full">
    <div id={id} data-shared-border-cell="" role={alert ? "alert" : "status"} className="min-w-0 px-single py-1 text-sm [overflow-wrap:anywhere]">{said ? message : null}</div>
    {children}
  </SharedBorderRow>;
  return children ? <div role="group" aria-labelledby={id} className="flex min-w-0 max-w-full flex-col">{row}</div> : row;
}

export { useSharedBorderFrameRef, useSharedBorderBox, sharedBorderlessBoxProps };
