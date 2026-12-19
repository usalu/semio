/** 🪟️ Scheduled UI access under the hidden `show` URL argument, and visible inert previews. */
import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { courseRelease, pageVisibility, shownCourse, showMode, type CourseView, type ShowMode } from "@semio-tech/course";
import { Notice } from "../🪟️chrome/🟦️.tsx";
import type { CourseLocale, CourseText } from "../🌐️i18n/🟦️.ts";

/** 🎚️ The mode the `show` argument of `search` names (`?show=peak`); `normal` when it is absent or unknown. The argument is hidden: nothing on the page links, labels or explains it, and it is neither stored nor changed by navigation.
 * @see ../../../../🔨️modules/👁️views/🟦️.ts — the modes and the decision */
export function showOf(search = typeof window === "undefined" ? "" : window.location.search): ShowMode {
  return showMode(new URLSearchParams(search).get("show"));
}

/** 🚧️ Every UI entry uses the same visibility decision of the core in the mode of the address, including ordinary deep links: only an `open` page, topic, quiz or question is usable. */
export function clientAccess(course: CourseView | undefined, page: string, at: number, task?: string): boolean {
  return course === undefined || pageVisibility(course, page, at, showOf(), task) === "open";
}

/** 👁️ Whether a question of a quiz is listed at all: only a hidden one, which `normal` leaves out, is not. */
export function taskListed(course: CourseView | undefined, quiz: string, task: string, at: number): boolean {
  return course === undefined || pageVisibility(course, quiz, at, showOf(), task) !== "hidden";
}

/** 🫥️ The course a client lists at `at`: in the `normal` mode without what is not unlocked, so that grids, counts, pagers and addresses derive from what exists. The same object for as long as the same things are listed. */
export function useShownCourse(course: CourseView | undefined, at: number): CourseView | undefined {
  const mode = useMemo(() => showOf(), []);
  const last = useRef<CourseView | undefined>(undefined);
  return useMemo(() => {
    if (course === undefined) return undefined;
    const next = shownCourse(course, at, mode);
    const before = last.current;
    last.current = before !== undefined && JSON.stringify(before) === JSON.stringify(next) ? before : next;
    return last.current;
  }, [course, at, mode]);
}

/** ⏰️ Wakes at the next release and when the browser regains attention, without polling. */
export function useReleaseClock(course: CourseView | undefined, now: () => number = Date.now): number {
  const [at, setAt] = useState(now);
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | undefined;
    const update = (): void => {
      clearTimeout(timer);
      const instant = now();
      setAt(instant);
      const next = Math.min(...Object.values(course?.unlocks ?? {}).filter((value): value is number => value !== null && value > instant));
      if (Number.isFinite(next)) timer = setTimeout(update, Math.min(next - instant, 2_147_483_647));
    };
    update();
    window.addEventListener("focus", update);
    document.addEventListener("visibilitychange", update);
    return () => {
      clearTimeout(timer);
      window.removeEventListener("focus", update);
      document.removeEventListener("visibilitychange", update);
    };
  }, [course?.unlocks, now]);
  return at;
}

/** 🌫️ The tint every content that is not available yet wears, over the content it leaves loaded and visible beneath: the one look of a locked page, a locked task and a clip that is not hosted yet. */
export function UnavailableTint(props: { readonly children?: ReactNode }): ReactNode {
  return <div data-course-unavailable-tint="" className={`course-access-tint absolute inset-0 z-10 flex items-center justify-center text-foreground ${props.children === undefined ? "pointer-events-none" : "pointer-events-auto"}`}>{props.children}</div>;
}

/** 📅️ A release instant as the date of the learner's language ("12.01.2027"); `undefined` while the release is unknown or not a date. */
export function releaseDate(release: number | null | undefined, locale: CourseLocale): string | undefined {
  return release == null || !Number.isFinite(new Date(release).getTime()) ? undefined : new Intl.DateTimeFormat(locale, { dateStyle: "medium" }).format(release);
}

/** 🔒️ What a locked page or task shows. A locked page with a `frame` (its page header) shows no content at all: the frame, an info notice "this topic opens on <date>" and `back`, the way out. Any other locked content (a task, a page without a frame) stays rendered exactly as its unlocked self behind a tint with no operable descendants, with the notice on top; the gate is its own stacking context, so the tint never covers a neighbour. */
export function AccessGate(props: { readonly course: CourseView | undefined; readonly page: string; readonly task?: string; readonly at: number; readonly locale: CourseLocale; readonly text: CourseText; readonly frame?: ReactNode; readonly back?: ReactNode; readonly children: ReactNode }): ReactNode {
  if (clientAccess(props.course, props.page, props.at, props.task)) return props.children;
  const release = props.course === undefined ? undefined : courseRelease(props.course, props.page, props.task);
  const date = releaseDate(release, props.locale);
  const lockKey = props.task === undefined ? props.page : `${props.page}/${props.task}`;
  if (props.frame !== undefined) {
    return (
      <div data-course-locked={lockKey} className="course-container course-stack">
        {props.frame}
        <Notice tone="info" icon="lock" className="course-locked-notice mx-auto w-full max-w-[44rem]" action={props.back}>{date === undefined ? props.text("course.access.locked") : props.text("course.access.lockedPage", { date })}</Notice>
      </div>
    );
  }
  return (
    <div data-course-locked={lockKey} className="course-access-gate relative flex h-full min-h-0 w-full flex-1 flex-col" style={{ isolation: "isolate" }}>
      <div inert aria-hidden="true" className="course-access-preview flex min-h-0 flex-1 flex-col pointer-events-none select-none" onClickCapture={(event) => { event.preventDefault(); event.stopPropagation(); }} onKeyDownCapture={(event) => { event.preventDefault(); event.stopPropagation(); }}>{props.children}</div>
      <UnavailableTint>
        <Notice tone="info" icon="lock">{date === undefined ? props.text("course.access.locked") : props.text("course.access.opens", { date })}</Notice>
      </UnavailableTint>
    </div>
  );
}
