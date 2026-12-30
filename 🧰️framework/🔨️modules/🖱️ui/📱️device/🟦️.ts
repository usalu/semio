// #region 🧲️Header
/** 🔏️ The ONE viewport-breakpoint policy of the shell, written once and read by every target.
 *
 * `AGENTS.md` orders the devices desktop → mobile → tablet, and the settings surface has always exposed
 * all three (`ElementsSurfaceDevice`); until this module the AUTOMATIC detection was binary, so `tablet`
 * existed only as a manual override a user had to find. The policy lives here — not in the React target
 * and not in the wgpu dock — because both renderers must answer the same viewport with the same device or
 * the two shells stop being byte-parity.
 *
 * Pure: no React, no DOM, no media-query object. The React target turns these into `matchMedia`
 * subscriptions; the wgpu target compares its own `screen_w`. Both go through
 * {@link elementsSurfaceDeviceForViewport}.
 *
 * @see `🧰️framework/🔨️modules/🖱️ui/📱️device/🧪️tests/🔬️unit/🟦️.ts` — including the parity assertion that
 * reads the wgpu dock's own Rust constants off disk. */
// #endregion 🧲️Header

// #region 📱️Device
/** 🖥️ Document-level device chrome a shell paints for — the automatic value comes from
 * {@link elementsSurfaceDeviceForViewport}, and a user may still pin one in settings. */
export type ElementsSurfaceDevice = "desktop" | "tablet" | "mobile";

/** 📞️ Widest viewport that is still a PHONE. One flat panel stack, no dock anchors, no tab drag.
 * Byte-parity with `dock::MODE_DOCK_MOBILE_MAX_WIDTH_PX` in
 * `📺️renderer/🧑‍🎨engine/🧱️elements/🛰️Dock/🎯️targets/🧊️wgpu/🦀️.rs`. */
export const UI_MOBILE_MAX_WIDTH_PX = 767;

/** 📴️ Tallest viewport that is a PHONE however wide: a phone held sideways, too short to stack windows and their bars. */
export const UI_MOBILE_MAX_HEIGHT_PX = 499;

/** 📲️ Widest viewport that is still a TABLET: wide enough for the dock anchors a phone cannot carry,
 * too narrow for the desktop's simultaneous multi-panel layout. Byte-parity with
 * `dock::MODE_DOCK_TABLET_MAX_WIDTH_PX`. */
export const UI_TABLET_MAX_WIDTH_PX = 1023;

/** ❓️ Shared media query of the viewports on which shells switch to the automatic mobile device. */
export const UI_MOBILE_MEDIA_QUERY = `(max-width: ${UI_MOBILE_MAX_WIDTH_PX}px), (max-height: ${UI_MOBILE_MAX_HEIGHT_PX}px)`;

/** ❔️ Shared viewport band that is a tablet: above both phone breakpoints, at or below the tablet width.
 * Deliberately a BAND, not `(max-width: …)` — a phone also matches `max-width: 1023px`, and a query
 * that both devices match cannot decide between them. */
export const UI_TABLET_MEDIA_QUERY = `(min-width: ${UI_MOBILE_MAX_WIDTH_PX + 1}px) and (max-width: ${UI_TABLET_MAX_WIDTH_PX}px) and (min-height: ${UI_MOBILE_MAX_HEIGHT_PX + 1}px)`;

/**
 * 📏️ The device a viewport IS. The ONE place the thresholds are compared.
 *
 * All bounds are inclusive maxima, as the CSS `(max-width: Npx)` and `(max-height: Npx)` media features are — 767 wide or
 * 499 high is a phone, 768 by 500 is a tablet, 1024 by 500 is a desktop. A non-finite measure reads as large: the widest
 * layout is the one that degrades most safely when the measurement itself is missing (SSR, a pane measured before layout).
 */
export const elementsSurfaceDeviceForViewport = ({ width, height }: { readonly width: number; readonly height: number }): ElementsSurfaceDevice => {
  if ((Number.isFinite(width) && width <= UI_MOBILE_MAX_WIDTH_PX) || (Number.isFinite(height) && height <= UI_MOBILE_MAX_HEIGHT_PX)) return "mobile";
  if (Number.isFinite(width) && width <= UI_TABLET_MAX_WIDTH_PX) return "tablet";
  return "desktop";
};

/** 🔎️ The device two already-evaluated media-query matches imply — the React target's path, where the
 * width itself is never read. `mobile` wins over `tablet` so a stale or overlapping pair of matches can
 * never resolve to the wider layout on a phone. */
export const elementsSurfaceDeviceForMatches = (matches: { readonly mobile: boolean; readonly tablet: boolean }): ElementsSurfaceDevice =>
  matches.mobile ? "mobile" : matches.tablet ? "tablet" : "desktop";

/** 📱️ Whether a device collapses the eight dock anchors into ONE flat panel stack. Only a phone does:
 * a tablet is wide enough to carry the anchors, which is the whole reason it is its own breakpoint. */
export const elementsSurfaceDeviceIsMobile = (device: ElementsSurfaceDevice): boolean => device === "mobile";

/** 🖱️ Whether a device may drag tabs between dock anchors — false on a phone, where there is nothing to
 * drop into (`🐚️Shell/🎯️targets/🧊️wgpu/🦀️.rs`'s `startTabDrag: mobile ? noopDrag : startTabDrag`). */
export const elementsSurfaceDeviceSupportsTabDrag = (device: ElementsSurfaceDevice): boolean => device !== "mobile";

/** 📌️ A layout a person can pin wherever the window is not a phone. */
export type ElementsSurfaceLayout = "desktop" | "tablet";

/**
 * 🧱️ The device painted once desktop and tablet are a choice.
 *
 * A phone stays a phone: the choice is not offered there. On a wider window an explicit choice wins,
 * so a desktop-width window can be pinned to tablet (touch targets) and a tablet-width window can be
 * pinned to desktop. With no choice yet, the measured device stands.
 */
export const elementsSurfaceDeviceForLayout = (measured: ElementsSurfaceDevice, layout: ElementsSurfaceLayout | undefined): ElementsSurfaceDevice => {
  if (measured === "mobile") return "mobile";
  return layout ?? measured;
};
// #endregion 📱️Device

// #region 📐 Available viewport
/** 📐 CSS length shells use instead of `100vh`. `100vh` is the screen (large viewport) and on mobile
 * includes the strip the browser toolbar covers; this is the available viewport, kept live by the host
 * boot script from `visualViewport`. */
export const UI_AVAILABLE_HEIGHT = "var(--ui-available-height, 100dvh)";

/**
 * 👀️ Pixels of the viewport the user can actually see.
 *
 * `innerHeight` / `100vh` is the screen. `visualHeight` is `visualViewport.height` — the available
 * height under the browser toolbar. A missing or non-positive visual reading falls back to the screen
 * so a host without `visualViewport` still fills the window.
 */
export function availableViewportHeightPx(reading: { readonly innerHeight: number; readonly visualHeight?: number | null }): number {
  const visual = reading.visualHeight;
  const height = typeof visual === "number" && visual > 0 ? visual : reading.innerHeight;
  if (!(height > 0) || !Number.isFinite(height)) return 0;
  return Math.round(height);
}
// #endregion 📐 Available viewport

