/** 🪟️ The quiz's pieces of the semio card language, split by owner: the cards (`🧱️cards`), the controls (`🎚️controls`),
 * the record tables (`🧮️records`) and the live region (`🔊️announce`), re-exported here as the one public surface, plus
 * the device the window measures and the view of a page behind an overview card.
 *
 * @see ../../../../../../🔨️modules/🖱️ui/🧱️elements/🃏️OverviewCard/🟦️.tsx — the shared card
 */

import { useSyncExternalStore } from "react";
import { cn, elementsSurfaceDeviceForMatches, useMediaQuery, UI_MOBILE_MEDIA_QUERY, UI_TABLET_MEDIA_QUERY, type ElementsSurfaceDevice } from "@semio-tech/ui-react/chrome";

export { cn };
export * from "./🧱️cards/🟦️.tsx";
export * from "./🎚️controls/🟦️.tsx";
export * from "./🧮️records/🟦️.tsx";
export * from "./🔊️announce/🟦️.tsx";

/** 📲️ The device the window measures: the system's width bands, except that a touch screen wider than the tablet band — a
 * landscape tablet of 1024 px and more — is a tablet too, so its controls keep the finger size in either orientation.
 * @see https://www.w3.org/WAI/WCAG22/Understanding/target-size-enhanced.html */
export function useMeasuredDevice(): ElementsSurfaceDevice {
  return elementsSurfaceDeviceForMatches({ mobile: useMediaQuery(UI_MOBILE_MEDIA_QUERY), tablet: useMediaQuery(`${UI_TABLET_MEDIA_QUERY}, (pointer: coarse)`) });
}

/** 👁️ How a page behind a card of the overview is shown: opened full size, or revealed clear while its card is
 * hovered or focused (else blurred behind the glass, inert). */
export interface PaneView {
  readonly opened: boolean;
  readonly revealed: boolean;
}

/** 📐️ The device classes of the course layer, narrowest first; the tokens' media queries start at the same widths (`🧬️schema/🎨️design-tokens`). */
export const COURSE_CLASSES = ["phone", "phone-wide", "tablet", "laptop-s", "laptop", "desktop", "ultra"] as const;

/** 📐️ One of the {@link COURSE_CLASSES}. */
export type CourseClass = (typeof COURSE_CLASSES)[number];

const COURSE_CLASS_FROM = [0, 480, 768, 1024, 1280, 1600, 2048] as const;

/** 📐️ The class of a window `width` by `height` px: by its width, except that a touch screen shorter than 500 px and at least 480 px wide — a phone held sideways — is a wide phone.
 * @see ../../../../../🧬️schema/🎨️design-tokens/🔣️.json — the widths */
export function courseClassOf(width: number, height: number, coarse: boolean): CourseClass {
  if (coarse && height < 500 && width >= 480 && width < 1024) return "phone-wide";
  let found = 0;
  COURSE_CLASS_FROM.forEach((from, index) => {
    if (width >= from) found = index;
  });
  return COURSE_CLASSES[found]!;
}

function subscribeWindow(notify: () => void): () => void {
  window.addEventListener("resize", notify);
  return () => window.removeEventListener("resize", notify);
}

function windowClass(): CourseClass {
  return courseClassOf(window.innerWidth, window.innerHeight, window.matchMedia?.("(pointer: coarse)").matches === true);
}

/** 📏️ The {@link CourseClass} of the window, kept current while it is resized; the root of the client names it as `data-course-class`. */
export function useCourseClass(): CourseClass {
  return useSyncExternalStore(subscribeWindow, windowClass, () => "laptop");
}
