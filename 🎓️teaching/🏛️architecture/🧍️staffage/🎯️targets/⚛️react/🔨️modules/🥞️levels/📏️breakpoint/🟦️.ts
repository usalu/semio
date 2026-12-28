/** 📏️ The viewport decision shared by early route loading and React layout. */
import { useMediaQuery, UI_MOBILE_MEDIA_QUERY, UI_TABLET_MEDIA_QUERY } from "@semio-tech/ui-react/chrome";

export type Breakpoint = "desktop" | "tablet" | "mobile";
const SHORT_TOUCH_MEDIA = "(max-height: 480px) and (pointer: coarse)";

function decide(narrow: boolean, shortTouch: boolean, tablet: boolean): Breakpoint {
  return narrow || shortTouch ? "mobile" : tablet ? "tablet" : "desktop";
}

/** 🧭️ Reads the layout before the app starts loading its route. */
export function readBreakpoint(view: Window | null): Breakpoint {
  const matches = (query: string) => view?.matchMedia?.(query).matches ?? false;
  return decide(matches(UI_MOBILE_MEDIA_QUERY), matches(SHORT_TOUCH_MEDIA), matches(UI_TABLET_MEDIA_QUERY));
}

/** 🧭️ Tracks the active layout when the device rotates or its window changes size. */
export function useBreakpoint(): Breakpoint {
  return decide(useMediaQuery(UI_MOBILE_MEDIA_QUERY), useMediaQuery(SHORT_TOUCH_MEDIA), useMediaQuery(UI_TABLET_MEDIA_QUERY));
}
