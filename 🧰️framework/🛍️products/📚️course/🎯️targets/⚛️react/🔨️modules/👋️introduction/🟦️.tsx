/** 🎓️ Course and overview guidance through the shared repository introduction mechanism. */
import { Suspense, lazy, useEffect, useLayoutEffect, useMemo, useState, type ReactElement } from "react";
import type { IntroductionDefinition, IntroductionStepDefinition } from "@semio-tech/framework";
import type { CourseView } from "@semio-tech/course";
import { localized, courseText, type CourseLocale } from "../🌐️i18n/🟦️.ts";

/** 📥️ Fetches the shared walkthrough element: a visitor who has not read the introduction needs it on the first screen, so the client asks for it beside the home screen instead of after it. */
export function loadIntroduction(): Promise<unknown> {
  return import("@semio-tech/ui-react/introduction");
}

const Introduction = lazy(() => import("@semio-tech/ui-react/introduction").then(({ UIIntroduction }) => ({ default: UIIntroduction })));

/** 🌐️ The element id of the navbar's language switch: the welcome step lifts it above its veil, so a visitor whose browser language is not the one they read can switch before the tour ends. */
export const COURSE_LANGUAGE_ANCHOR = "course.nav.language";

/** 🗺️ Localized, declarative steps anchored to the root overview's cards. */
export function courseIntroduction(course: CourseView, locale: CourseLocale, logo?: string): IntroductionDefinition {
  const text = courseText(locale);
  const anchor = (page: string): string => `course.home.${page}`;
  const step = (id: string, title: string, body: string, introduce: string | null): IntroductionStepDefinition => ({ id: "course.introduction." + id, title, body, introduce, show: introduce === null ? [COURSE_LANGUAGE_ANCHOR] : [], placement: introduce === null ? "center" : "bottom", interactions: [], ordered: false, logos: introduce === null && logo !== undefined ? [{ src: logo, darkSrc: null, alt: "", href: null }] : [], demonstrations: [] });
  return {
    title: localized(course.introduction.title, locale),
    steps: [
      step("welcome", localized(course.introduction.title, locale), course.introduction.paragraphs.map(paragraph => localized(paragraph, locale)).join("\n\n"), null),
      step("learner", text("course.identity.signIn"), text("course.introduction.learner"), anchor("learner")),
      step("quizzes", text("course.home.quizzes"), text("course.introduction.quizzes"), anchor("quizzes")),
      step("board", text("course.leaderboard.title"), text("course.introduction.leaderboard"), anchor("board")),
      step("badges", text("course.home.badges"), text("course.introduction.badges"), anchor("badges")),
      step("preferences", text("course.preferences.title"), text("course.introduction.preferences"), anchor("prefs")),
    ],
  };
}

/** 🧱️ The elements that bound the free viewport of the walkthrough: the sheet of a phone stays below the top bar and above the footer. */
export const COURSE_INTRODUCTION_BARS = { top: "[data-course-bar], .course-app > header", bottom: "[data-course-footer], .course-footer" } as const;

/** 📏️ The width of the callout on wide screens: 28 rem, the measure of the course's running text. */
export const COURSE_INTRODUCTION_WIDTH_REM = 28;

/** 👋️ A dismissible walkthrough above the overview: a bubble beside the introduced tile, a bottom sheet on phones, never over the tile or its controls. */
export function CourseIntroduction(props: { readonly course: CourseView; readonly locale: CourseLocale; readonly logo?: string; readonly onDismiss: () => void; readonly onPageChange?: (page: string | undefined) => void }): ReactElement {
  const introduction = useMemo(() => courseIntroduction(props.course, props.locale, props.logo), [props.course, props.locale, props.logo]);
  const coachmark = useMemo(() => ({ chromeSelectors: COURSE_INTRODUCTION_BARS, formatProgress: (current: number, total: number) => courseText(props.locale)("course.introduction.progress", { current, total }), widthRem: COURSE_INTRODUCTION_WIDTH_REM }), [props.locale]);
  const [stepIndex, setStepIndex] = useState(0);
  useLayoutEffect(() => props.onPageChange?.(introduction.steps[stepIndex]?.introduce?.split(".").at(-1)), [introduction, stepIndex, props.onPageChange]);
  useEffect(() => () => props.onPageChange?.(undefined), [props.onPageChange]);
  return <Suspense fallback={null}><Introduction introduction={introduction} stepIndex={stepIndex} onStepIndexChange={setStepIndex} onDismiss={props.onDismiss} presentation="coachmark" coachmark={coachmark} /></Suspense>;
}
