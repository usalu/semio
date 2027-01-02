/** 📏️ The viewport decision shared by early route loading and React layout. */
import { useMediaQuery, UI_MOBILE_MAX_HEIGHT_PX, UI_MOBILE_MAX_WIDTH_PX, UI_TABLET_MAX_WIDTH_PX } from "@semio-tech/ui-react/chrome";

export type Breakpoint = "desktop" | "tablet" | "mobile";
const NARROW_MEDIA = `(max-width: ${UI_MOBILE_MAX_WIDTH_PX}px)`;
const SHORT_TOUCH_MEDIA = `(max-height: ${UI_MOBILE_MAX_HEIGHT_PX}px) and (pointer: coarse)`;
const TABLET_WIDTH_MEDIA = `(max-width: ${UI_TABLET_MAX_WIDTH_PX}px)`;

function decide(narrow: boolean, shortTouch: boolean, tablet: boolean): Breakpoint {
  return narrow || shortTouch ? "mobile" : tablet ? "tablet" : "desktop";
}

/** 🧭️ Reads the layout before the app starts loading its route. */
export function readBreakpoint(view: Window | null): Breakpoint {
  const matches = (query: string) => view?.matchMedia?.(query).matches ?? false;
  return decide(matches(NARROW_MEDIA), matches(SHORT_TOUCH_MEDIA), matches(TABLET_WIDTH_MEDIA));
}

/** 🧭️ Tracks the active layout when the device rotates or its window changes size. */
export function useBreakpoint(): Breakpoint {
  return decide(useMediaQuery(NARROW_MEDIA), useMediaQuery(SHORT_TOUCH_MEDIA), useMediaQuery(TABLET_WIDTH_MEDIA));
}
