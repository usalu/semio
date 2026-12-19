/** 🔢️ The values of the quiz's card language that are no components — the cell markers, the table roles, the live-region hook, the icon-host rules, the device classes and the context of a frame's neighbours — in a module of their own, so that every component module of the chrome exports components only and a hot update of one never invalidates the whole course.
 *
 * @see ../🟦️.tsx — the one public surface that re-exports them
 */

import { createContext, useCallback, useEffect, useRef, useState, useSyncExternalStore } from "react";
import { elementsSurfaceDeviceForMatches, useMediaQuery, UI_MOBILE_MEDIA_QUERY, UI_TABLET_MEDIA_QUERY, type ElementsSurfaceDevice, type IconName } from "@semio-tech/ui-react/chrome";
import type { TaskKind } from "@semio-tech/course";

/** 🧩️ The attributes that make an element a cell of a shared-border group (its single divider lies after it, none
 * after the last) and the group whose cells follow each other in a column; every divider is the one the design system's
 * `shared-border` rules draw, never a border of the cell itself.
 * @see ../../../../../../../🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css — the shared-border rules */
export const CELL = { "data-shared-border-cell": "" } as const;
export const GROUP = { "data-shared-border-group": "", "data-orientation": "vertical" } as const;
export const FRAME = { "data-shared-border-frame": "" } as const;
export const ROW = { "data-shared-border-group": "", "data-shared-border-cell": "" } as const;

/** 🗃️ The table role of every part of a table that folds into records where its card is too narrow for its columns
 * (`.course-records` around `.course-fold` or `.course-plot`): a folded part is no table box any more, and with its role
 * spelled out it stays a table, a row, a heading or a cell for assistive technology in every browser.
 * @see https://www.w3.org/TR/html-aria/#docconformance — the roles the elements have by themselves */
export const TABLE = {
  table: { role: "table" },
  group: { role: "rowgroup" },
  row: { role: "row" },
  column: { role: "columnheader", scope: "col" },
  name: { role: "rowheader", scope: "row" },
  cell: { role: "cell" },
} as const;

/** 🔈️ What a polite live region says: the message and how many were said before it, so a repeated message is a new one. */
export interface Announcement {
  readonly message: string;
  readonly serial: number;
}

/** 🗨️ The message of a polite live region, and the function that replaces it — after `delayMs` without a newer one, so
 * a burst of changes is announced once, by its last message. */
export function useAnnouncement(delayMs = 0): { readonly announcement: Announcement; readonly announce: (message: string) => void } {
  const [announcement, setAnnouncement] = useState<Announcement>({ message: "", serial: 0 });
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);
  const announce = useCallback(
    (message: string) => {
      const say = (): void => setAnnouncement((said) => ({ message, serial: said.serial + 1 }));
      clearTimeout(timer.current);
      if (delayMs <= 0) say();
      else timer.current = setTimeout(say, delayMs);
    },
    [delayMs],
  );
  return { announcement, announce };
}

/** 🧭️ The pages beside the one a frame shows, in reading order, and the way to open one. */
export interface PageSiblings {
  readonly previous?: { readonly page: string; readonly title: string };
  readonly next?: { readonly page: string; readonly title: string };
  readonly open: (page: string) => void;
  readonly previousLabel: (title: string) => string;
  readonly nextLabel: (title: string) => string;
  readonly label: string;
}

/** 🧭️ What a frame shows at its end as the way on: provided by the overview around every page it renders. */
export const PageSiblingsContext = createContext<PageSiblings | null>(null);

/** 🔡️ `emoji` asking for text presentation: every emoji variation selector (VS16) becomes the text one (VS15), so a
 * sequence such as ❄️ renders from the monochrome emoji face like 🔥 and 🧲 instead of falling back to a colour font. */
export function textPresentation(emoji: string): string {
  return emoji.replaceAll("️", "︎");
}

/** 🖥️ What an icon plays for: its host — the element it stands in (marked `data-icon-host`: a chip, a row, a value
 * card, a bin's heading, a task button) or the title chip of its card. Hosts never nest. A pointer that hovers a host
 * (desktop) or a keyboard focus on or inside it loops its icons; a tap on it (tablet, phone) plays them once. */
export const ICON_HOSTS = '[data-icon-host], [data-slot="course-card-title-chip"]';

/** ⏱️ One loop of an icon's microanimation, the length of a tap's play. */
export const ICON_LOOP_MS = 3200;

const tapped = new WeakMap<Element, ReturnType<typeof setTimeout>>();

/** 👆️ Plays the icons of the host a touch or pen pointer went down on once, from the start even when they still play;
 * a mouse plays them by hovering instead. */
export function playTappedIcons(target: EventTarget | null, pointerType: string): void {
  if (pointerType === "mouse" || !(target instanceof Element)) return;
  const host = target.closest(ICON_HOSTS);
  if (host === null || host.querySelector(".course-glyph[data-motion]") === null) return;
  clearTimeout(tapped.get(host));
  host.removeAttribute("data-icon-tapped");
  void host.getBoundingClientRect();
  host.setAttribute("data-icon-tapped", "");
  tapped.set(
    host,
    setTimeout(() => host.removeAttribute("data-icon-tapped"), ICON_LOOP_MS),
  );
}

/** 🗂️ The icon of each task kind in its card's title chip. */
export const TASK_KIND_ICONS: { readonly [K in TaskKind]: IconName } = { classification: "layout-grid", sorting: "list", matching: "link" };

/** 📲️ The device the window measures: the system's width bands, except that a touch screen wider than the tablet band — a
 * landscape tablet of 1024 px and more — is a tablet too, so its controls keep the finger size in either orientation.
 * @see https://www.w3.org/WAI/WCAG22/Understanding/target-size-enhanced.html */
export function useMeasuredDevice(): ElementsSurfaceDevice {
  return elementsSurfaceDeviceForMatches({ mobile: useMediaQuery(UI_MOBILE_MEDIA_QUERY), tablet: useMediaQuery(`${UI_TABLET_MEDIA_QUERY}, (pointer: coarse)`) });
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

let measuredClass: CourseClass | undefined;

function forgetClass(): void {
  measuredClass = undefined;
}

/** ⚡️ The class of the window as last measured: reading the window size and the pointer media query forces a layout, and every component that follows the class asks on every render, so the answer is kept until the window is resized. */
function windowClass(): CourseClass {
  if (measuredClass === undefined) {
    window.addEventListener("resize", forgetClass);
    measuredClass = courseClassOf(window.innerWidth, window.innerHeight, window.matchMedia?.("(pointer: coarse)").matches === true);
  }
  return measuredClass;
}

/** 📏️ The {@link CourseClass} of the window, kept current while it is resized; the root of the client names it as `data-course-class`. */
export function useCourseClass(): CourseClass {
  return useSyncExternalStore(subscribeWindow, windowClass, () => "laptop");
}
