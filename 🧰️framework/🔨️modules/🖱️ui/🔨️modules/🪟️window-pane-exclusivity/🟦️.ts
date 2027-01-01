import { shellInputLayersV1 } from "../🐚️shell-input/🟦️.ts";
import chromeParityConstants from "../../🧬️schema/📐️chrome-parity-constants/🧮️values.json";
import type { Anchor } from "../⚓️panel-anchor/🟦️.ts";

/** 🪟️ Narrow windows show one chrome pane body at a time: the chips stay a row of tabs, panes never overlap. */
export type WindowPaneId = "engagement" | "search" | "measures" | "utility";

export type WindowPaneOpen = Readonly<Record<WindowPaneId, boolean>>;

export const windowPanePriority: readonly WindowPaneId[] = ["engagement", "search", "measures", "utility"];

/** 📐️ The horizontal span one open pane or panel covers, in pixels from a shared left edge. */
export type SpanPxV1 = { readonly leftPx: number; readonly rightPx: number };

/** 🧮️ Whether two spans share any width: the one geometric rule behind every exclusivity decision, for window panes and app panels alike. Touching edges do not overlap. */
export function spansOverlapV1(a: SpanPxV1, b: SpanPxV1): boolean {
  return a.leftPx < b.rightPx && b.leftPx < a.rightPx;
}

/** 📏️ A window body narrower than this cannot hold two pane bodies side by side. */
export const windowPaneExclusiveMaxWidthPx = chromeParityConstants.sizes.windowPaneCompactBelowPx;

/** 📐️ A centered search pane must fit between both corner panes in the usable top row. */
export function windowPanesExclusive(bodyWidthPx: number, open: WindowPaneOpen, widthsPx: { readonly engagement: number; readonly search: number; readonly measures: number }): boolean {
  if (bodyWidthPx <= 0) return false;
  const left = open.engagement ? widthsPx.engagement : 0;
  const right = open.measures ? widthsPx.measures : 0;
  const required = open.search ? 2 * Math.max(left, right) + widthsPx.search : left + right;
  return bodyWidthPx < Math.max(windowPaneExclusiveMaxWidthPx, required);
}

/** 🔎️ The pane bodies that are actually shown: everything open, or in an exclusive (narrow) window only the pane opened last, falling back to the highest priority open pane. */
export function resolveWindowPaneExpansion(open: WindowPaneOpen, last: WindowPaneId | null, exclusive: boolean): WindowPaneOpen {
  if (!exclusive) return open;
  const shown = last && open[last] ? last : windowPanePriority.find((id) => open[id]);
  return { engagement: shown === "engagement", search: shown === "search", measures: shown === "measures", utility: shown === "utility" };
}

/** 🕳️ The quick-action group hangs under the Actions chip and would be covered by an open top-row pane body in an exclusive window. */
export function windowQuickActionsCovered(expanded: WindowPaneOpen, exclusive: boolean): boolean {
  return exclusive && (expanded.search || expanded.measures);
}

/** 📐️ The horizontal span one open pane covers, in pixels from the left edge of the window body. */
export type WindowPaneSpanV1 = { readonly leftPx: number; readonly rightPx: number };

/** 🧱️ The padding that keeps a window's viewport beside its open panes. */
export type WindowViewportInsetV1 = { readonly leftPx: number; readonly rightPx: number };

/** 🔭️ A viewport narrower than this is not worth keeping beside the panes; they overlay it instead. */
export const windowViewportMinWidthPx = 160;

/** 🔭️ A pane or panel only claims the viewport's side when it covers at least this share of the window body's height; shorter ones overlay it. */
export const windowViewportCoverMinShare = 0.5;

/** 🔭️ Where a window's viewport keeps rendering while panes are open: the widest strip of the body that no pane covers, or no inset when that strip is narrower than {@link windowViewportMinWidthPx}. */
export function windowViewportInsetV1(bodyWidthPx: number, panes: readonly WindowPaneSpanV1[], minViewportPx: number = windowViewportMinWidthPx): WindowViewportInsetV1 {
  const none: WindowViewportInsetV1 = { leftPx: 0, rightPx: 0 };
  const covered = panes
    .map((pane) => ({ from: Math.max(0, pane.leftPx), to: Math.min(bodyWidthPx, pane.rightPx) }))
    .filter((span) => span.to > span.from)
    .sort((a, b) => a.from - b.from);
  if (covered.length === 0) return none;
  let best = { from: 0, to: 0 };
  let cursor = 0;
  for (const span of covered) {
    if (span.from - cursor > best.to - best.from) best = { from: cursor, to: span.from };
    cursor = Math.max(cursor, span.to);
  }
  if (bodyWidthPx - cursor > best.to - best.from) best = { from: cursor, to: bodyWidthPx };
  return best.to - best.from < minViewportPx ? none : { leftPx: Math.round(best.from), rightPx: Math.round(bodyWidthPx - best.to) };
}

/** 🧰️ Whether a window shows its utility bar without being asked: never on a phone, else once its body holds the bar and as much drawing beside it. */
export function windowUtilityBarOpensAtStartV1(bodyWidthPx: number, barWidthPx: number, mobile: boolean): boolean {
  return !mobile && bodyWidthPx >= 2 * barWidthPx;
}

/** 📦️ A rectangle in viewport pixels. */
export type WindowRectV1 = { readonly left: number; readonly right: number; readonly top: number; readonly bottom: number };

/** 🛬️ How far the shell docks that lie over the lower half of a window body reach up from its bottom edge: top-anchored panes stop that much higher, so their last rows and footers are never covered. Docks that miss the body, or reach into its upper half (they claim the viewport's side instead, {@link windowViewportCoverMinShare}), reserve nothing. */
export function windowBottomDockReservePx(body: WindowRectV1, docks: readonly WindowRectV1[]): number {
  const middle = body.top + (body.bottom - body.top) * windowViewportCoverMinShare;
  return Math.round(docks.reduce((reserve, dock) => dock.right > body.left && dock.left < body.right && dock.bottom > dock.top && dock.top >= middle && dock.top < body.bottom ? Math.max(reserve, body.bottom - dock.top) : reserve, 0));
}

/** 🛗️ How far the chrome rows lying over the lower half of a surface reach up from its bottom edge: a bar docked in that surface
 * ends that much higher, so it is never covered. Chrome that misses the surface or starts in its upper half reserves nothing. */
export function windowBottomChromeInsetPx(surface: WindowRectV1, chrome: readonly WindowRectV1[]): number {
  const middle = (surface.top + surface.bottom) / 2;
  return chrome.reduce((inset, row) => row.right > surface.left && row.left < surface.right && row.bottom > Math.max(row.top, middle) && row.top < surface.bottom ? Math.max(inset, surface.bottom - Math.max(row.top, surface.top)) : inset, 0);
}

/** 🧱️ The shell edge an {@link Anchor} grows from. */
export type AppPanelEdgeV1 = "top" | "bottom" | "left" | "right";

/** 🧭️ The edge an anchor grows from: the top and bottom rows hold three anchors each, the side edges one. */
export function appPanelEdgeV1(anchor: Anchor): AppPanelEdgeV1 {
  if (anchor.startsWith("top")) return "top";
  if (anchor.startsWith("bottom")) return "bottom";
  return anchor.startsWith("left") ? "left" : "right";
}

/** 🛰️ One open app panel: the anchor it grows from and the horizontal span it covers. */
export type AppPanelSpanV1 = SpanPxV1 & { readonly anchor: Anchor };

/** 📍️ Where a panel of the given width sits on a host row that starts at `hostLeftPx`: flush left, flush right or centred, never wider than the host. */
export function appPanelSpanV1(anchor: Anchor, widthPx: number, hostLeftPx: number, hostWidthPx: number): AppPanelSpanV1 {
  const width = Math.max(0, Math.min(widthPx, hostWidthPx));
  const leftPx = anchor.endsWith("left") || anchor === "left-middle" ? hostLeftPx : anchor.endsWith("right") || anchor === "right-middle" ? hostLeftPx + hostWidthPx - width : hostLeftPx + (hostWidthPx - width) / 2;
  return { anchor, leftPx, rightPx: leftPx + width };
}

/** 🚪️ The open app panels that must close when `opening` opens: those on its edge whose span overlaps it, so panels that sit side by side stay open together. */
export function appPanelsToCloseV1(opening: AppPanelSpanV1, open: readonly AppPanelSpanV1[]): readonly Anchor[] {
  const edge = appPanelEdgeV1(opening.anchor);
  return open.filter((panel) => panel.anchor !== opening.anchor && appPanelEdgeV1(panel.anchor) === edge && spansOverlapV1(panel, opening)).map((panel) => panel.anchor);
}

/** ⎋️ The panel Escape closes: the one opened last among those still open. */
export function appPanelEscapeTargetV1(openOrder: readonly Anchor[], isOpen: (anchor: Anchor) => boolean): Anchor | null {
  for (let index = openOrder.length - 1; index >= 0; index--) if (isOpen(openOrder[index]!)) return openOrder[index]!;
  return null;
}

/** 🎚️ Escape closes the innermost open surface: a popover first (it owns its Escape), then a window pane, then an app panel; a lower rank is innermost. */
export const ESCAPE_RANK_PANE_V1 = 0;
/** 🎯️ A panel holding the focus closes before anything outside it takes the key: a running tool, a window pane, the step back to the drawing. */
export const ESCAPE_RANK_FOCUSED_V1 = -2;
export const ESCAPE_RANK_PANEL_V1 = 1;

/** 🧩️ One surface that may close on Escape: `handle` closes it and answers whether it did. */
export type EscapeSurfaceV1 = { readonly rank: number; readonly handle: (event: KeyboardEvent) => boolean };

/** ⎋️ The innermost surface that takes this Escape: surfaces are tried in rank order (registration order within a rank) and the first whose `handle` answers true wins, so a surface with nothing to close, or an inline edit that keeps its own Escape, lets it pass outward. */
export function escapeSurfaceClaimV1(surfaces: readonly EscapeSurfaceV1[], event: KeyboardEvent): EscapeSurfaceV1 | null {
  return [...surfaces].sort((a, b) => a.rank - b.rank).find((surface) => surface.handle(event)) ?? null;
}

const escapeSurfaces = new Set<EscapeSurfaceV1>();

/** 🫧️ A floating control handles Escape before the pane or panel underneath it. */
export const ESCAPE_OWNING_POPUPS_V1 = '[data-popover-boundary],[data-select-boundary],[role="menu"]';

/** 🛡️ Guard the addressed shell while one of its own layers or a page popup is open. */
export function popupOwnsEscapeV1(target: EventTarget | null): boolean {
  return shellInputLayersV1(target, ESCAPE_OWNING_POPUPS_V1).length > 0;
}

const escapeKeepers = new Set<(event: KeyboardEvent) => boolean>();

/** 🛡️ Registers content that uses Escape itself, such as a canvas with a running gesture: while `keeps` answers true no surface closes and the key travels on. Returns the unregister function. */
export function registerEscapeKeeperV1(keeps: (event: KeyboardEvent) => boolean): () => void {
  escapeKeepers.add(keeps);
  return () => void escapeKeepers.delete(keeps);
}

const onEscapeKeyDown = (event: KeyboardEvent): void => {
  if (event.key !== "Escape" || event.defaultPrevented || event.isComposing || popupOwnsEscapeV1(event.target)) return;
  const target = event.target;
  if (target instanceof Element && target.matches('input[data-draft-dirty="true"],textarea[data-draft-dirty="true"]')) return;
  if ([...escapeKeepers].some((keeps) => keeps(event))) return;
  if (escapeSurfaceClaimV1([...escapeSurfaces], event) === null) return;
  event.preventDefault();
  event.stopPropagation();
};

/** 📌️ Registers a surface with the one document-level Escape arbiter, which runs in the capture phase so no focused control or global key binding swallows the key first. Returns the unregister function. */
export function registerEscapeSurfaceV1(rank: number, handle: (event: KeyboardEvent) => boolean): () => void {
  const surface: EscapeSurfaceV1 = { rank, handle };
  if (escapeSurfaces.size === 0) document.addEventListener("keydown", onEscapeKeyDown, true);
  escapeSurfaces.add(surface);
  return () => {
    escapeSurfaces.delete(surface);
    if (escapeSurfaces.size === 0) document.removeEventListener("keydown", onEscapeKeyDown, true);
  };
}

