// #region 🧲️Header
// 💻️ framework/ui/elements/🔝️Navbar/component.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// 2026 Kinan Sarakbi <kinan.sarak@gmail.com>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
// #endregion 🧲️Header

// #region 🔌️Adapters
import { useSharedBorderFrameRef } from "../🗂️WindowChrome/shared-border.ts";
import * as React from "react";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { glassClass } from "../../🔨️modules/🌈️surface-presentation/🟦️.ts";
import { SurfaceScope, getLevelZClass } from "../🌈️Surface/🟦️.tsx";
import { useShellScopeOptional } from "../🐚️ShellScope/🟦️.tsx";
import { useShellChromePanelBoxes } from "../../🔨️modules/🛟️chrome-safe-area/🟦️.tsx";
// #endregion 🔌️Adapters

// #region 🩺️Navbar
// Top navigation bar with icon items.
// Consumers MUST provide NavbarItem entries.

/**
 * 🎚️ Configuration interface for a single navbar item.
 **/
export interface NavbarItem {
  content: React.ReactNode;
  className?: string;
  key?: React.Key;
  /** 🎯️ When true, positions the item absolutely so it is centered relative to the full navbar width, independent of sibling item widths — but never across the flow row's own chrome; see {@link navbarCenteredLeftV1}. */
  centered?: boolean;
}

/** ↔️ One horizontal interval of a chrome band, in whole pixels measured from the band's own left edge. */
export type NavbarSpanV1 = { readonly left: number; readonly right: number };

/** 🧱️ Whether one flow-row child actually OCCUPIES its box. A filler ({@link navbarFillItem}) renders
 * nothing, so its wide `flex-1` box is exactly the room a centered item may use; every other child paints
 * chrome a centered item must stay clear of. */
export function navbarFlowChildOccupiesV1(child: { readonly childElementCount: number; readonly textContent: string | null }): boolean {
  return child.childElementCount > 0 || (child.textContent ?? "").trim().length > 0;
}

/** 🛟️ The widest horizontal band of a `width`-wide chrome bar that no occupied span covers.
 *
 * A centered navbar item is absolutely positioned, so it is invisible to the flow row's own layout and
 * will happily paint (and swallow clicks for) the chrome parked at the bar's edges. Measured on
 * 2026-09-14 at 1280 px: the playground's centered cluster ran 264→1017 while the `top-right`
 * `PanelChromeTabBar` started at 947 and paints at `z-40` inside the dock's stacking context, so
 * `document.elementFromPoint` at the navbar `Viewer` button's own centre resolved to
 * `framework.panel.inspection` and the role switch was unreachable by pointer
 * (`📓️role-switch-regression-2026-09-14.md`). A bar whose every pixel is occupied answers its whole
 * width rather than a zero-width band: displacing an item into nothing is not an improvement. */
export function navbarFreeBandV1(width: number, occupied: readonly NavbarSpanV1[]): NavbarSpanV1 {
  const clamped = occupied
    .map((span) => ({ left: Math.max(0, Math.min(width, span.left)), right: Math.max(0, Math.min(width, span.right)) }))
    .filter((span) => span.right > span.left)
    .sort((left, right) => left.left - right.left);
  const merged: NavbarSpanV1[] = [];
  for (const span of clamped) {
    const last = merged[merged.length - 1];
    if (last !== undefined && span.left <= last.right) merged[merged.length - 1] = { left: last.left, right: Math.max(last.right, span.right) };
    else merged.push(span);
  }
  let band: NavbarSpanV1 = { left: 0, right: 0 };
  let cursor = 0;
  for (const span of [...merged, { left: width, right: width }]) {
    if (span.left - cursor > band.right - band.left) band = { left: cursor, right: span.left };
    cursor = Math.max(cursor, span.right);
  }
  return band.right > band.left ? band : { left: 0, right: width };
}

/** ⬅️ Left offset of a centered item: the bar's own centre whenever the item fits there without
 * crossing {@link navbarFreeBandV1}'s edges, and otherwise the nearest position inside the band. An item
 * wider than the band starts at the band's left edge — its own `max-width` is what makes it fit, so this
 * is a fixed point rather than a step that re-measures into a different answer. The offset snaps to the
 * nearest whole pixel INSIDE the band, so a sub-pixel band edge is never crossed (the unrounded position
 * when no whole pixel fits). */
export function navbarCenteredLeftV1(width: number, band: NavbarSpanV1, contentWidth: number): number {
  const latest = band.right - contentWidth;
  if (latest <= band.left) return band.left;
  const [first, last] = [Math.ceil(band.left), Math.floor(latest)];
  const left = Math.min(Math.max((width - contentWidth) / 2, band.left), latest);
  return first > last ? left : Math.min(Math.max(Math.round(left), first), last);
}

/** 🔌️ The trailing chrome a host parks at the navbar's end — the fullscreen toggle and whatever sits just before it. */
export type NavbarTrailingChrome = React.ComponentType<{ readonly beforeFullscreen?: React.ReactNode; readonly showFullscreenToggle?: boolean; readonly onFullscreenToggle?: () => void }>;

let navbarTrailingChrome: NavbarTrailingChrome | undefined;

/** 🪝️ Installs (or with `undefined` removes) the {@link NavbarTrailingChrome}; returns the one installed before. The React
 * target barrel installs its fullscreen-aware slot when it loads, so a page that imports only this element and never
 * shows the fullscreen toggle does not ship the shell around it; without one, `trailingBeforeFullscreen` renders as is. */
export function setNavbarTrailingChrome(component: NavbarTrailingChrome | undefined): NavbarTrailingChrome | undefined {
  const previous = navbarTrailingChrome;
  navbarTrailingChrome = component;
  return previous;
}

/**
 * 🎛️ Props interface for the Navbar component.
 **/
export interface NavbarProps {
  items: NavbarItem[];
  /** 🗣️ Accessible name of the navigation landmark (e.g. the site's name), so assistive technology can tell it apart. */
  label?: string;
  className?: string;
  showFullscreenToggle?: boolean;
  onFullscreenToggle?: () => void;
  /** 💬 Chrome parked immediately left of the fullscreen control (e.g. chat panel toggle). */
  trailingBeforeFullscreen?: React.ReactNode;
}

/**
 * 🕹️ Navbar holds the data fields for a Navbar record.
 *
 * 🪜️ The band stacks at the BASE level, never above it. A chrome-hosted {@link Panel} unfolds INTO this
 * band (see `chromeHostedOpenPanelPositionStyle`: its cap fills exactly the band
 * from edge to edge, in the slot `PanelChromeTabBar` empties while the panel is open), so a navbar painting
 * above `z-panel` would cover that cap and every row under it. `🎨️ui.css` has always forced
 * `z-index: var(--z-base) !important` here; this class said `z-navbar` and was simply never the truth —
 * a contradiction that cost ticket 26/09/02 three waves of "the navbar covers the catalogue".
 **/
/** 📏 Determines when a navigation band needs one horizontally scrollable row. */
export function navbarNeedsScrollRail(width: number, occupiedWidths: readonly number[], centeredWidth: number): boolean {
  return occupiedWidths.reduce((total, item) => total + item, centeredWidth) > width;
}

/** 🧭 Keeps centered controls together and moves them past edge controls when their shared band fills. */
function NavbarBandBody({ normalItems, centeredItems, trailing }: { normalItems: NavbarItem[]; centeredItems: NavbarItem[]; trailing?: React.ReactNode }) {
  const rowRef = React.useRef<HTMLDivElement | null>(null);
  const centerRef = React.useRef<HTMLDivElement | null>(null);
  const shell = useShellScopeOptional();
  const panels = useShellChromePanelBoxes(shell?.rootRef.current ?? undefined);
  const panelsRef = React.useRef(panels);
  panelsRef.current = panels;
  const scheduleRef = React.useRef<(() => void) | null>(null);
  const [layout, setLayout] = React.useState<{ left: number; width: number; offset: number } | null>(null);
  React.useLayoutEffect(() => {
    const row = rowRef.current;
    if (!row || typeof ResizeObserver !== "function") return;
    const measure = () => {
      const bounds = row.getBoundingClientRect();
      if (!bounds.width) return;
      const occupied = Array.from(row.children)
        .filter((child): child is HTMLElement => child instanceof HTMLElement && navbarFlowChildOccupiesV1(child))
        .map(child => {
          const rect = child.getBoundingClientRect();
          return { left: rect.left - bounds.left, right: rect.right - bounds.left };
        });
      occupied.push(...panelsRef.current.filter(({ key, box }) => key.startsWith("panel:") && box.top < bounds.bottom && box.bottom > bounds.top).map(({ box }) => ({ left: box.left - bounds.left, right: box.right - bounds.left })));
      const centerWidth = centerRef.current?.getBoundingClientRect().width ?? 0;
      const free = navbarFreeBandV1(bounds.width, occupied);
      const left = free.left;
      const width = free.right - free.left;
      const offset = Math.max(0, navbarCenteredLeftV1(bounds.width, free, centerWidth) - left);
      setLayout(previous => previous?.left === left && previous.width === width && previous.offset === offset ? previous : { left, width, offset });
    };
    let frame: number | null = null, disposed = false;
    let observed = new Set<Element>();
    const observer = new ResizeObserver(() => schedule());
    const sync = () => {
      const next = new Set<Element>([row, ...row.children, ...(centerRef.current ? [centerRef.current] : [])]);
      for (const element of observed) if (!next.has(element)) observer.unobserve(element);
      for (const element of next) if (!observed.has(element)) observer.observe(element);
      observed = next;
      measure();
    };
    const schedule = () => { if (!disposed && frame === null) frame = requestAnimationFrame(() => { frame = null; if (!disposed) sync(); }); };
    scheduleRef.current = schedule;
    const mutations = new MutationObserver(schedule);
    mutations.observe(row.parentElement ?? row, { childList: true, subtree: true, characterData: true });
    row.addEventListener("scroll", schedule, { passive: true });
    sync();
    return () => {
      disposed = true; scheduleRef.current = null;
      if (frame !== null) cancelAnimationFrame(frame);
      row.removeEventListener("scroll", schedule);
      observer.disconnect();
      mutations.disconnect();
    };
  }, []);
  React.useLayoutEffect(() => { scheduleRef.current?.(); }, [centeredItems.length, normalItems.length, panels]);
  return (
    <div data-slot="navbar-band" className="relative h-full min-w-0">
      <div ref={rowRef} data-shared-border-group="" className="flex items-center min-w-0 h-full overflow-x-auto overscroll-x-contain [scrollbar-width:none]">
        {normalItems.map((item, index) => (
          <div key={item.key ?? index} data-slot="navbar-item" className={cn("h-full flex shrink-0 items-center min-w-0", item.className)}>
            {item.content}
          </div>
        ))}
        {trailing}
      </div>
      {centeredItems.length > 0 && (
        <div className="absolute top-0 h-full overflow-x-auto overscroll-x-contain [scrollbar-width:none]" style={layout ? { left: layout.left, width: layout.width } : { left: 0, width: "100%" }}>
          <div ref={centerRef} className="flex h-full w-max max-w-full items-center" style={layout ? { marginLeft: layout.offset } : undefined}>
            {centeredItems.map((item, index) => (
              <div key={item.key ?? index} data-slot="navbar-centered" data-shared-border-group="" className={cn("h-full flex min-w-0 items-center", item.className)}>
                {item.content}
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}

function NavbarTrailing({ beforeFullscreen, showFullscreenToggle, onFullscreenToggle }: { readonly beforeFullscreen?: React.ReactNode; readonly showFullscreenToggle: boolean; readonly onFullscreenToggle?: () => void }) {
  if (!showFullscreenToggle && !beforeFullscreen) return null;
  const Trailing = navbarTrailingChrome;
  return Trailing ? <Trailing beforeFullscreen={beforeFullscreen} showFullscreenToggle={showFullscreenToggle} onFullscreenToggle={onFullscreenToggle} /> : <>{beforeFullscreen}</>;
}

function Navbar({ items, label, className, showFullscreenToggle = true, onFullscreenToggle, trailingBeforeFullscreen }: NavbarProps) {
  const borderRef = useSharedBorderFrameRef<HTMLElement>();
  const normalItems = items.filter((item) => !item.centered);
  const centeredItems = items.filter((item) => item.centered);
  const body = (
    <NavbarBandBody
      normalItems={normalItems}
      centeredItems={centeredItems}
      trailing={<NavbarTrailing beforeFullscreen={trailingBeforeFullscreen} showFullscreenToggle={showFullscreenToggle} onFullscreenToggle={onFullscreenToggle} />}
    />
  );
  return (
    <nav ref={borderRef} id="ui.navbar" aria-label={label} data-slot="navbar" data-shared-border-frame="" data-shared-border-edges="bottom" data-shared-border-hover="" data-level="panel" data-glass-chip="" data-ui-reveal-region="navbar" data-elevation-root="" className={cn("relative h-[var(--navbar-band-height)]", getLevelZClass("base"), glassClass, className)}>
      <SurfaceScope level="panel" fill="glass">{body}</SurfaceScope>
    </nav>
  );
}

export { Navbar, NavbarBandBody };

//#region 🩺️SemioLogo
/** 🎨️ Round dark semio emblem for navbar and chrome. */
export function SemioLogo({ className, style }: { className?: string; style?: React.CSSProperties }) {
  return (
    <svg viewBox="0 0 350 350" className={className} style={style} xmlns="http://www.w3.org/2000/svg">
      <path d="M270.589 28.413a175 175 0 0151.24 241.804A175 175 0 0180.155 322.07 175 175 0 0127.691 80.528a175 175 0 01241.408-53.076" fill="#001117" />
      <path d="M76.25 271.933l35-35.808V118.75h-35z" fill="#fa9500" stroke="#f7f3e3" strokeWidth="2.5" strokeMiterlimit="5" />
      <g fill="#ff344f" stroke="#f7f3e3" strokeWidth="2.5" strokeMiterlimit="5">
        <path d="M76.25 113.75h155.563l37.66-37.5H76.25zM236.263 273.75l-.013-155.606 37.5-37.62V273.75z" />
      </g>
      <g fill="#34d1bf" stroke="#f7f3e3" strokeWidth="2.5" strokeMiterlimit="5">
        <path d="M160.467 273.75h70.783v-37.5h-34.169zM160.468 193.75h70.782v-37.5h-34.169z" />
      </g>
    </svg>
  );
}
//#endregion 🩺️SemioLogo

//#region 🏷️ShellBrandLogo
/** 🏷️ Renders a shell brand's raw inline-SVG mark in navbar chrome (first-party repo content authored in `framework/os/dev/brand`, injected as markup). */
export function ShellBrandLogo({ svg, className, style }: { svg: string; className?: string; style?: React.CSSProperties }) {
  return <span className={cn("inline-flex items-center [&>svg]:h-full [&>svg]:w-auto", className)} style={style} dangerouslySetInnerHTML={{ __html: svg }} />;
}
//#endregion 🏷️ShellBrandLogo

/** ➡️ Flex grow class that pushes trailing navbar chrome to the right edge. */
const navbarFillClassName = "flex-1 min-w-0";

/** 🫥️ Invisible navbar filler; use before trailing toggles when no center slot consumes the flex region. */
export function navbarFillItem(key = "navbarFill"): NavbarItem {
  return { key, className: navbarFillClassName, content: null };
}

// #endregion 🩺️Navbar
