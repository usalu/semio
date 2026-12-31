/** 🛟 Owns the chrome panel safe-area bookkeeping and the shell navbar trailing reserve that panels yield to. */
import { createChromeMeasurementV1 } from "./measurement.ts";
import { ephemeralMap } from "@semio-tech/framework-transient";
import * as React from "react";
import { reactHostPort } from "../../🧱️elements/🔌️Ports/⚛️react/🟦️.ts";
import { useShellScopeOptional } from "../../🧱️elements/🐚️ShellScope/🟦️.tsx";
import { resolveElementsSurfaceChromeRoot } from "../../🌓️appearance/🟦️.ts";
import { type Anchor, anchorHorizontal, anchorVertical } from "../⚓️panel-anchor/🟦️.ts";

export const shellNavbarTrailingEndWidthByRoot = ephemeralMap<HTMLElement, number>("framework.modules.ui.packages.typescript.targets.react.index.tsx.shellNavbarTrailingEndWidthByRoot");

export const shellNavbarTrailingEndWidthListenersByRoot = ephemeralMap<HTMLElement, Set<() => void>>("framework.modules.ui.packages.typescript.targets.react.index.tsx.shellNavbarTrailingEndWidthListenersByRoot");

/** ↔ Measured trailing navbar chrome width (fullscreen toggle footprint) for this shell. */
export function useShellNavbarTrailingEndWidthPx(root?: HTMLElement): number {
  const key = resolveElementsSurfaceChromeRoot(root);
  return reactHostPort.useSyncExternalStore(
    (onStoreChange) => {
      if (!key) return () => {};
      let listeners = shellNavbarTrailingEndWidthListenersByRoot.get(key);
      if (!listeners) {
        listeners = new Set();
        shellNavbarTrailingEndWidthListenersByRoot.set(key, listeners);
      }
      listeners.add(onStoreChange);
      return () => listeners.delete(onStoreChange);
    },
    () => (key ? (shellNavbarTrailingEndWidthByRoot.get(key) ?? 0) : 0),
    () => 0,
  );
}

/** 🍔️ Where each shell's leading navbar controls (the menu bar) end, in CSS pixels from the shell's left edge. */
const shellNavbarLeadingEndByRoot = ephemeralMap<HTMLElement, number>("framework.modules.ui.modules.chrome-safe-area.shellNavbarLeadingEndByRoot");
const shellNavbarLeadingEndListenersByRoot = ephemeralMap<HTMLElement, Set<() => void>>("framework.modules.ui.modules.chrome-safe-area.shellNavbarLeadingEndListenersByRoot");

/** 🍔️ Publishes where the leading navbar controls of a shell end, so an open top-left panel starts beside them (`0`: none). */
export function publishShellNavbarLeadingEndPx(root: HTMLElement | undefined, end: number): void {
  const key = resolveElementsSurfaceChromeRoot(root);
  if (!key || end < 0 || end === (shellNavbarLeadingEndByRoot.get(key) ?? 0)) return;
  shellNavbarLeadingEndByRoot.set(key, end);
  for (const listener of shellNavbarLeadingEndListenersByRoot.get(key) ?? []) listener();
}

/** 🍔️ The published end of a shell's leading navbar controls. */
export function useShellNavbarLeadingEndPx(root?: HTMLElement): number {
  const key = resolveElementsSurfaceChromeRoot(root);
  return reactHostPort.useSyncExternalStore(
    (onStoreChange) => {
      if (!key) return () => {};
      let listeners = shellNavbarLeadingEndListenersByRoot.get(key);
      if (!listeners) {
        listeners = new Set();
        shellNavbarLeadingEndListenersByRoot.set(key, listeners);
      }
      listeners.add(onStoreChange);
      return () => listeners.delete(onStoreChange);
    },
    () => (key ? (shellNavbarLeadingEndByRoot.get(key) ?? 0) : 0),
    () => 0,
  );
}

/** 📦️ An axis-aligned viewport box in CSS pixels — the one geometry currency of the safe area,
 * so a caller can state a box it has not laid out yet ({@link Window}'s right-edge chrome column) as
 * readily as one it measured ({@link safeAreaBoxFromRect}). */
export interface SafeAreaBox {
  readonly left: number;
  readonly top: number;
  readonly right: number;
  readonly bottom: number;
}

/** 🪟️ The part of a content rect that window chrome rows cover: pixels from its top edge to the lowest top-docked chip, and from its bottom edge to the highest bottom-docked chip. */
export interface WindowChromeInsets {
  readonly top: number;
  readonly right: number;
  readonly bottom: number;
  readonly left: number;
}

/** 🛟️ One chip (pill) of a window's chrome rows with the dock edge it sits on. */
export interface WindowChromeChip {
  readonly box: SafeAreaBox;
  readonly dock: "top" | "bottom";
}

const NO_WINDOW_CHROME_INSETS: WindowChromeInsets = Object.freeze({ top: 0, right: 0, bottom: 0, left: 0 });

/** 📐️ Insets the chip rows put on `content`: a chip only counts while it overlaps the content rect, and the result rounds outward to whole pixels. Chips over the content's side edges are rows, not docks, so `left` and `right` stay 0. */
export function windowChromeInsets(content: SafeAreaBox, chips: readonly WindowChromeChip[]): WindowChromeInsets {
  let top = 0;
  let bottom = 0;
  for (const { box, dock } of chips) {
    if (!safeAreaBoxesOverlap(box, content)) continue;
    if (dock === "top") top = Math.max(top, box.bottom - content.top);
    else bottom = Math.max(bottom, content.bottom - box.top);
  }
  return top <= 0 && bottom <= 0 ? NO_WINDOW_CHROME_INSETS : { top: Math.ceil(Math.max(0, top)), right: 0, bottom: Math.ceil(Math.max(0, bottom)), left: 0 };
}

/** 📏️ Live {@link windowChromeInsets} of `element` (a window's content, e.g. its canvas) against the chip rows of its nearest `window-body`: the Actions, Search and Window Options pills at the top and the Utilities pill at the bottom. Open panes count only through their own chip row, not their body, so framing never shrinks for an open panel. */
export function measureWindowChromeInsets(element: Element | null | undefined): WindowChromeInsets {
  return element ? windowChromeInsets(safeAreaBoxFromRect(element.getBoundingClientRect()), windowChromeChips(element)) : NO_WINDOW_CHROME_INSETS;
}

/** 🏷️ The chips of the chrome rows over `element`'s window. */
function windowChromeChips(element: Element): readonly WindowChromeChip[] {
  const body = element.closest('[data-slot="window-body"]');
  if (!body) return [];
  const overlaySelector = '[data-slot$="-overlay"]';
  const chips: WindowChromeChip[] = [];
  for (const chip of body.querySelectorAll<HTMLElement>("[data-window-frame-chip]")) {
    const overlay = chip.closest(overlaySelector);
    const dock = chip.dataset.dock;
    if (!overlay || overlay.closest('[data-slot="window-body"]') !== body || (dock !== "top" && dock !== "bottom")) continue;
    let frames = 0;
    for (let node: Element | null = chip.parentElement; node && node !== overlay; node = node.parentElement) if (node.hasAttribute("data-window-frame")) frames++;
    if (frames === 1) chips.push({ box: safeAreaBoxFromRect(chip.getBoundingClientRect()), dock });
  }
  for (const quick of body.querySelectorAll<HTMLElement>('[data-slot="window-engagement-quick-actions"]')) chips.push({ box: safeAreaBoxFromRect(quick.getBoundingClientRect()), dock: "top" });
  return chips;
}

/** 📌️ Keeps `--window-chrome-{top,bottom}-{start,end}` of `ref` at the live insets of the chip rows, the top ones per half and the bottom ones of the whole footer row, so overlays docked to a window's corners stay clear of them without rendering again and a panel on one side moves only that side; `mounted` turns true with the render that attaches `ref`. */
export function useWindowChromeInsetVariables(ref: { readonly current: HTMLElement | null }, mounted = true): void {
  reactHostPort.useEffect(() => {
    const element = ref.current, body = element?.closest('[data-slot="window-body"]');
    if (!element || !body) return;
    let frame = 0;
    const measure = () => {
      frame = 0;
      const box = safeAreaBoxFromRect(element.getBoundingClientRect()), chips = windowChromeChips(element), middle = (box.left + box.right) / 2, { bottom } = windowChromeInsets(box, chips);
      for (const [side, half] of [["start", { ...box, right: middle }], ["end", { ...box, left: middle }]] as const) {
        const insets = { top: windowChromeInsets(half, chips).top, bottom };
        for (const edge of ["top", "bottom"] as const) {
          const name = `--window-chrome-${edge}-${side}`, value = `${insets[edge]}px`;
          if (element.style.getPropertyValue(name) !== value) element.style.setProperty(name, value);
        }
      }
    };
    const schedule = () => { frame ||= requestAnimationFrame(measure); };
    const resized = new ResizeObserver(schedule), changed = new MutationObserver((records) => { if (records.some((record) => !element.contains(record.target))) schedule(); });
    resized.observe(element);
    changed.observe(body, { childList: true, subtree: true, attributes: true, attributeFilter: ["class", "style", "data-dock"] });
    body.addEventListener("transitionend", schedule);
    measure();
    return () => {
      cancelAnimationFrame(frame);
      resized.disconnect();
      changed.disconnect();
      body.removeEventListener("transitionend", schedule);
    };
  }, [ref, mounted]);
}

/** 🎛️ One open anchored chrome {@link Panel}'s occupied viewport box, with the anchor it grew from. */
export interface ChromePanelOccupancy {
  readonly key: string;
  readonly anchor: Anchor;
  readonly box: SafeAreaBox;
}

/** 🆓️ Which axis an in-window affordance is free to yield on. Floating panes and content overlays take
 * `"either"`, i.e. whichever single axis clears the chrome panel with the smaller displacement. */
export type SafeAreaYield = "inline" | "block" | "either";

/** ⚓️ How far an affordance must move off its anchor's own two edges to clear the chrome panels
 * over it — at most one axis is ever non-zero. */
export interface ChromePanelSafeArea {
  readonly inlinePx: number;
  readonly blockPx: number;
}

const CHROME_PANEL_SAFE_AREA_CLEAR: ChromePanelSafeArea = Object.freeze({ inlinePx: 0, blockPx: 0 });

const NO_CHROME_PANEL_OCCUPANCIES: readonly ChromePanelOccupancy[] = Object.freeze([]);

/** 🗃️ A measured DOM rect as a {@link SafeAreaBox}, rounded to whole pixels so a sub-pixel
 * reflow of an unchanged panel never re-publishes and never re-renders its readers. */
export function safeAreaBoxFromRect(rect: DOMRect): SafeAreaBox {
  return { left: Math.round(rect.left), top: Math.round(rect.top), right: Math.round(rect.right), bottom: Math.round(rect.bottom) };
}

function safeAreaBoxesEqual(a: SafeAreaBox, b: SafeAreaBox): boolean {
  return a.left === b.left && a.top === b.top && a.right === b.right && a.bottom === b.bottom;
}

function safeAreaBoxesOverlap(a: SafeAreaBox, b: SafeAreaBox): boolean {
  return a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top;
}

// 🐚️ Keyed by shell root (falling back to `document.documentElement` outside any shell), one entry per
// open anchored chrome panel — all eight anchors can be open at once, and two shells on one page must
// never overwrite each other's measured boxes.
const shellChromePanelBoxesByRoot = ephemeralMap<HTMLElement, Map<string, ChromePanelOccupancy>>("framework.modules.ui.packages.typescript.targets.react.index.tsx.shellChromePanelBoxesByRoot");

const shellChromePanelSnapshotByRoot = ephemeralMap<HTMLElement, readonly ChromePanelOccupancy[]>("framework.modules.ui.packages.typescript.targets.react.index.tsx.shellChromePanelSnapshotByRoot");

const shellChromePanelListenersByRoot = ephemeralMap<HTMLElement, Set<() => void>>("framework.modules.ui.packages.typescript.targets.react.index.tsx.shellChromePanelListenersByRoot");

/** 📢️ Publishes (or, with `box: null`, retracts) one open anchored chrome panel's occupied
 * viewport box. An anchored panel floats OVER the canvas region in the app root's stacking context (see
 * {@link anchorPositionStyle} and `📐️Layout`), so it is the only party that knows the box it occupies —
 * window content painted under it cannot derive that from its own layout, and cannot win the corner back
 * on z-index either, since the two live in different stacking contexts. This registry is the single
 * publication of that geometry; {@link chromePanelSafeArea} is the single rule read off it. */
export function publishShellChromePanelBox(root: HTMLElement | undefined, key: string, anchor: Anchor, box: SafeAreaBox | null): void {
  const rootKey = resolveElementsSurfaceChromeRoot(root);
  if (!rootKey) return;
  let entries = shellChromePanelBoxesByRoot.get(rootKey);
  if (!entries) {
    if (box === null) return;
    entries = new Map();
    shellChromePanelBoxesByRoot.set(rootKey, entries);
  }
  if (box === null) {
    if (!entries.delete(key)) return;
  } else {
    const published = entries.get(key);
    if (published && published.anchor === anchor && safeAreaBoxesEqual(published.box, box)) return;
    entries.set(key, { key, anchor, box });
  }
  shellChromePanelSnapshotByRoot.set(rootKey, entries.size === 0 ? NO_CHROME_PANEL_OCCUPANCIES : Object.freeze([...entries.values()]));
  for (const listener of shellChromePanelListenersByRoot.get(rootKey) ?? []) listener();
}

/** 🍱️ Every open anchored chrome panel of this shell, as the boxes they occupy — the single
 * observable any in-window affordance reserves itself against. */
export function useShellChromePanelBoxes(root?: HTMLElement): readonly ChromePanelOccupancy[] {
  const rootKey = resolveElementsSurfaceChromeRoot(root);
  return reactHostPort.useSyncExternalStore(
    (onStoreChange) => {
      if (!rootKey) return () => {};
      let listeners = shellChromePanelListenersByRoot.get(rootKey);
      if (!listeners) {
        listeners = new Set();
        shellChromePanelListenersByRoot.set(rootKey, listeners);
      }
      listeners.add(onStoreChange);
      return () => listeners.delete(onStoreChange);
    },
    () => (rootKey ? (shellChromePanelSnapshotByRoot.get(rootKey) ?? NO_CHROME_PANEL_OCCUPANCIES) : NO_CHROME_PANEL_OCCUPANCIES),
    () => NO_CHROME_PANEL_OCCUPANCIES,
  );
}

/** 📏️ How far a measured box may stick out of its host and still count as inside: browsers report fractional boxes a fraction of a pixel off their host's edge. */
const SAFE_AREA_SUBPIXEL_PX = 1;

/** 🧭️ Sweep sorted forbidden displacement intervals, preserving the requested axis gap and host bounds. */
function chromePanelAxisReserve(affordance: SafeAreaBox, host: SafeAreaBox, panels: readonly SafeAreaBox[], inline: boolean, direction: number, gap: number): number {
  if (!direction) return 0;
  const a = inline ? [affordance.left, affordance.right, affordance.top, affordance.bottom] : [affordance.top, affordance.bottom, affordance.left, affordance.right];
  const h = inline ? [host.left, host.right, host.top, host.bottom] : [host.top, host.bottom, host.left, host.right];
  if (a[2]! < h[2]! - SAFE_AREA_SUBPIXEL_PX || a[3]! > h[3]! + SAFE_AREA_SUBPIXEL_PX) return 0;
  const intervals = panels.flatMap((panel) => {
    const p = inline ? [panel.left, panel.right, panel.top, panel.bottom] : [panel.top, panel.bottom, panel.left, panel.right];
    if (a[2]! >= p[3]! || a[3]! <= p[2]!) return [];
    return [direction > 0 ? [p[0]! - a[1]! - gap, p[1]! - a[0]! + gap] : [a[0]! - p[1]! - gap, a[1]! - p[0]! + gap]];
  }).sort((a,b) => a[0]! - b[0]!);
  let offset = 0;
  for (const interval of intervals) {
    if (interval[0]! >= offset) break;
    if (interval[1]! > offset) offset = Math.ceil(interval[1]!);
  }
  const start = a[0]! + direction * offset;
  const end = a[1]! + direction * offset;
  return offset > 0 && start >= h[0]! && end <= h[1]! ? offset : 0;
}

/** 🛡️ Clear every overlapping shell panel along one authored anchor axis, including panels reached after
 * moving. Preserve the axis gap, round outward, and stay entirely inside the actual host. The smallest
 * viable displacement wins; block wins ties. No overlap or no fit leaves placement unchanged.
 * {@link chromePanelSafeAreaStyle} applies this reserve; the native twin consumes the same Shell corpus. */
export function chromePanelSafeArea(affordance: SafeAreaBox, host: SafeAreaBox, anchor: Anchor, panels: readonly SafeAreaBox[], yieldAxis: SafeAreaYield, gapPx: number): ChromePanelSafeArea {
  if (!panels.some((panel) => safeAreaBoxesOverlap(panel, affordance))) return CHROME_PANEL_SAFE_AREA_CLEAR;
  const vertical = anchorVertical(anchor);
  const horizontal = anchorHorizontal(anchor);
  const block = yieldAxis === "inline" ? 0 : chromePanelAxisReserve(affordance, host, panels, false, vertical === "top" ? 1 : vertical === "bottom" ? -1 : 0, gapPx);
  const inline = yieldAxis === "block" ? 0 : chromePanelAxisReserve(affordance, host, panels, true, horizontal === "left" ? 1 : horizontal === "right" ? -1 : 0, gapPx);
  if (block > 0 && (inline === 0 || block <= inline)) return { inlinePx: 0, blockPx: block };
  if (inline > 0) return { inlinePx: inline, blockPx: 0 };
  return CHROME_PANEL_SAFE_AREA_CLEAR;
}

/** 🤏️ The width down to which an open pane narrows itself to stay beside a dock instead of under it. */
export const CHROME_OPEN_PANE_MIN_WIDTH_PX = 120;

/** 🧱️ The shift an OPEN pane's whole body needs to stay reachable: its header is graded against every panel ({@link chromePanelSafeArea} on {@link chromePanelHeadBox}), its body only against the docks that cover at least `minShare` of the host's height — the ones that claim the viewport's side — so short chip rows and bands the tall body merely grazes never pin it. The wider of the two shifts wins. A pane whose full width does not fit beside such a dock still moves there while {@link CHROME_OPEN_PANE_MIN_WIDTH_PX} are left, and narrows itself to that room. */
export function chromePanelOpenSafeArea(affordance: SafeAreaBox, host: SafeAreaBox, anchor: Anchor, panels: readonly SafeAreaBox[], yieldAxis: SafeAreaYield, gapPx: number, headPx: number, minShare: number, priorityHead?: { readonly bounds: SafeAreaBox; readonly obstacle: SafeAreaBox }): ChromePanelSafeArea {
  const head = chromePanelSafeArea(priorityHead?.bounds ?? chromePanelHeadBox(affordance, anchor, headPx), host, anchor, priorityHead ? [...panels, priorityHead.obstacle] : panels, yieldAxis, gapPx);
  const tall = panels.filter((panel) => panel.bottom - panel.top >= (host.bottom - host.top) * minShare);
  const body = chromePanelSafeArea(affordance, host, anchor, tall, yieldAxis, gapPx);
  const fitted = body.inlinePx + body.blockPx > head.inlinePx + head.blockPx ? body : head;
  if (fitted.inlinePx + fitted.blockPx > 0 || yieldAxis === "block") return fitted;
  const width = Math.min(affordance.right - affordance.left, CHROME_OPEN_PANE_MIN_WIDTH_PX);
  const narrow = anchorHorizontal(anchor) === "right" ? { ...affordance, left: affordance.right - width } : { ...affordance, right: affordance.left + width };
  return chromePanelSafeArea(narrow, host, anchor, tall, "inline", gapPx);
}

/** ↔️ Fits the whole top-right panel beside the navbar's trailing controls. */
export function chromeHostedPanelTrailingClearStyle(anchor: Anchor, trailingEndWidthPx: number) {
  if (anchor !== "top-right" || trailingEndWidthPx <= 0) return undefined;
  return { right: trailingEndWidthPx, maxWidth: `calc(100% - ${trailingEndWidthPx}px)` };
}

/** ↔️ Fits the whole top-left panel beside the navbar's leading controls, so the menu bar stays reachable. */
export function chromeHostedPanelLeadingClearStyle(anchor: Anchor, leadingEndPx: number) {
  if (anchor !== "top-left" || leadingEndPx <= 0) return undefined;
  return { left: leadingEndPx, maxWidth: `calc(100% - ${leadingEndPx}px)` };
}

/** 🪪️ The anchor-corner strip of an affordance (its header, `headPx` tall at its block edge): an open pane yields to the docks that cover ITS HEADER, not to every chip row or chrome band its tall body merely overlaps at the far end — those pinned it under the dock it should have cleared. */
export function chromePanelHeadBox(affordance: SafeAreaBox, anchor: Anchor, headPx: number): SafeAreaBox {
  return anchorVertical(anchor) === "bottom" ? { ...affordance, top: Math.max(affordance.top, affordance.bottom - headPx) } : { ...affordance, bottom: Math.min(affordance.bottom, affordance.top + headPx) };
}

/** 🖌️ {@link anchorPositionStyle}'s two edge insets, moved inward by a {@link chromePanelSafeArea}
 * — the flush `var(--spacing-single)` inset (or the caller's own `base`, e.g. a window content rail's
 * {@link windowChromeClearedTopOffset}) when the safe area is clear, so a shell with no open panel lays
 * out byte-for-byte as authored. A middle anchor has no edge to reserve on that axis. */
export function chromePanelSafeAreaStyle(anchor: Anchor, safeArea: ChromePanelSafeArea, base?: { readonly block?: string; readonly inline?: string }): React.CSSProperties {
  const vertical = anchorVertical(anchor);
  const horizontal = anchorHorizontal(anchor);
  const blockBase = base?.block ?? "var(--spacing-single)";
  const inlineBase = base?.inline ?? "var(--spacing-single)";
  const style: React.CSSProperties = {};
  if (vertical !== "middle") style[vertical] = safeArea.blockPx > 0 ? `calc(${blockBase} + ${safeArea.blockPx}px)` : blockBase;
  if (horizontal !== "middle") style[horizontal] = safeArea.inlinePx > 0 ? `calc(${inlineBase} + ${safeArea.inlinePx}px)` : inlineBase;
  return style;
}

/** 📏️ Live {@link chromePanelSafeArea} for one mounted affordance, measured against every open
 * anchored chrome panel of the enclosing shell.
 *
 * The affordance is graded on its UNRESERVED box — its measured rect with the offset this hook currently
 * applies taken back off — so a rail that has already stepped clear of a panel does not read as clear,
 * drop its offset and step back under it. */
export function useChromePanelSafeArea({
  hostRef,
  affordanceRef,
  anchor,
  yieldAxis,
  gapPx = 0,
  enabled = true,
  headPx,
  openBodyShare,
  priorityPane,
}: {
  readonly hostRef: React.RefObject<HTMLElement | null>;
  readonly affordanceRef: React.RefObject<HTMLElement | null>;
  readonly anchor: Anchor;
  readonly yieldAxis: SafeAreaYield;
  readonly gapPx?: number;
  readonly enabled?: boolean;
  readonly headPx?: number;
  readonly openBodyShare?: number;
  readonly priorityPane?: HTMLElement;
}): ChromePanelSafeArea {
  const shellScope = useShellScopeOptional();
  const panels = useShellChromePanelBoxes(shellScope?.rootRef.current ?? undefined);
  const [safeArea, setSafeArea] = reactHostPort.useState<ChromePanelSafeArea>(CHROME_PANEL_SAFE_AREA_CLEAR);
  const appliedRef = reactHostPort.useRef<ChromePanelSafeArea>(CHROME_PANEL_SAFE_AREA_CLEAR);
  const [attached, setAttached] = reactHostPort.useState(false);
  reactHostPort.useEffect(() => setAttached(true), []);
  reactHostPort.useLayoutEffect(() => {
    const host = hostRef.current;
    const affordance = affordanceRef.current;
    const commit = (next: ChromePanelSafeArea) => {
      if (next.inlinePx === appliedRef.current.inlinePx && next.blockPx === appliedRef.current.blockPx) return;
      appliedRef.current = next;
      setSafeArea(next);
    };
    if (!enabled || !host || !affordance || (panels.length === 0 && !priorityPane)) {
      commit(CHROME_PANEL_SAFE_AREA_CLEAR);
      return;
    }
    const boxes = panels.map((panel) => panel.box);
    const priorityToggle = priorityPane?.querySelector('[data-slot="window-pane-chrome-toggle"]');
    const vertical = anchorVertical(anchor);
    const horizontal = anchorHorizontal(anchor);
    const sync = () => {
      const applied = appliedRef.current;
      const blockShift = vertical === "top" ? -applied.blockPx : vertical === "bottom" ? applied.blockPx : 0;
      const inlineShift = horizontal === "right" ? applied.inlinePx : horizontal === "left" ? -applied.inlinePx : 0;
      const unshift = (rect: SafeAreaBox): SafeAreaBox => ({ left: rect.left + inlineShift, top: rect.top + blockShift, right: rect.right + inlineShift, bottom: rect.bottom + blockShift });
      const unreserved = unshift(affordance.getBoundingClientRect());
      const hostBox = host.getBoundingClientRect();
      const obstacle = (priorityPane?.dataset.folded === "true" ? priorityToggle : priorityPane)?.getBoundingClientRect();
      if (openBodyShare !== undefined && headPx !== undefined) {
        const toggle = obstacle && affordance.querySelector('[data-slot="window-pane-chrome-toggle"]');
        const priorityHead = obstacle ? { bounds: toggle ? unshift(toggle.getBoundingClientRect()) : chromePanelHeadBox(unreserved, anchor, headPx), obstacle } : undefined;
        commit(chromePanelOpenSafeArea(unreserved, hostBox, anchor, boxes, yieldAxis, gapPx, headPx, openBodyShare, priorityHead));
      } else {
        commit(chromePanelSafeArea(headPx === undefined ? unreserved : chromePanelHeadBox(unreserved, anchor, headPx), hostBox, anchor, obstacle ? [...boxes, obstacle] : boxes, yieldAxis, gapPx));
      }
    };
    sync();
    const ownerWindow = host.ownerDocument.defaultView ?? window;
    const measurement = createChromeMeasurementV1(ownerWindow, sync);
    const resizeObserver = typeof ResizeObserver !== "undefined" ? new ResizeObserver(measurement.schedule) : null;
    resizeObserver?.observe(host);
    resizeObserver?.observe(affordance);
    if (priorityPane) resizeObserver?.observe(priorityPane);
    if (priorityToggle) resizeObserver?.observe(priorityToggle);
    const positionObserver = priorityPane && typeof MutationObserver !== "undefined" ? new MutationObserver(measurement.schedule) : null;
    if (priorityPane) positionObserver?.observe(priorityPane, { attributes: true, attributeFilter: ["style", "data-folded"] });
    ownerWindow.addEventListener("resize", measurement.schedule);
    return () => {
      resizeObserver?.disconnect();
      positionObserver?.disconnect();
      ownerWindow.removeEventListener("resize", measurement.schedule);
      measurement.close();
    };
  }, [affordanceRef, anchor, attached, enabled, gapPx, headPx, hostRef, openBodyShare, panels, priorityPane, yieldAxis]);
  return safeArea;
}
