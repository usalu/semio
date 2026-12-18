/** 🪧️ What the Quizze tile and the topic tiles show of what lies behind them: up to four topic rows with the learner's progress, a locked topic with the date it opens, and the way to all of them.
 * @see ../🟦️.tsx — the overview that hosts the tiles
 * @see ../../../../../../../🧬️schema/🔣️.json — `Topic`, `CourseView` and its `unlocks` */
import type { ReactElement } from "react";
import { courseRelease, type CourseView } from "@semio-tech/course";
import { Icon } from "@semio-tech/ui-react/chrome";
import type { CourseLocale, CourseText } from "../../🌐️i18n/🟦️.ts";
import { CELL, Glyph, ProgressLine, ROW } from "../../🪟️chrome/🟦️.tsx";
import { clientAccess, releaseDate } from "../../🔓️access/🟦️.tsx";
import type { CourseState } from "../../🧭️session/🧮️state/🟦️.ts";
import { HOME_PAGES } from "../../🧭️session/🧮️state/🟦️.ts";
import { pageLabel, pagesWithin } from "../🗺️pages/🟦️.ts";

/** 📈️ How far the learner is with a topic or a quiz: its quizzes and how many of them have a best result. */
export interface PageProgress {
  readonly total: number;
  readonly solved: number;
}

/** 📈️ The quizzes `page` (a topic, or a quiz of a course without topics) holds and how many the learner has solved. */
export function pageProgress(page: string, course: CourseView, best: Readonly<Record<string, unknown>>): PageProgress {
  const quizzes = course.topics?.find((topic) => topic.id === page)?.quizzes ?? [page];
  const known = quizzes.filter((quiz) => course.quizzes.some((candidate) => candidate.id === quiz));
  return { total: known.length, solved: known.filter((quiz) => best[quiz] !== undefined).length };
}

/** 🏷️ The emoji of a topic or quiz, if the page is one. */
export function pageEmoji(page: string, course: CourseView): string | undefined {
  return course.topics?.find((topic) => topic.id === page)?.emoji ?? course.quizzes.find((quiz) => quiz.id === page)?.emoji ?? course.assignments?.find((assignment) => assignment.id === page)?.emoji ?? course.clips?.find((clip) => clip.id === page)?.emoji;
}

const PREVIEW_ROWS = 4;

/** 🗂️ The preview of the Quizze tile: up to four topics (open ones first) as rows of an emoji, the name, "x of y solved" or the date it opens, and a thin progress line, then the link to all topics. */
export function QuizzesPreview(props: { readonly state: CourseState; readonly locale: CourseLocale; readonly text: CourseText; readonly at: number; readonly open: (page: string) => void }): ReactElement | null {
  const { state, locale, text, at } = props;
  const course = state.course;
  if (course === undefined) return null;
  const pages = pagesWithin(HOME_PAGES.quizzes, course);
  const ordered = [...pages.filter((page) => clientAccess(course, page, at)), ...pages.filter((page) => !clientAccess(course, page, at))].slice(0, PREVIEW_ROWS);
  const best = state.learnerView?.best ?? {};
  return (
    <>
      <ul role="list" {...ROW} className="course-preview-list">
        {ordered.map((page) => {
          const label = pageLabel(page, state, locale, text) ?? page;
          const open = clientAccess(course, page, at);
          const progress = pageProgress(page, course, best);
          const date = open ? undefined : releaseDate(courseRelease(course, page), locale);
          const caption = open ? text("course.home.solvedOf", { done: progress.solved, total: progress.total }) : date === undefined ? text("course.access.locked") : text("course.home.fromDate", { date });
          const body = (
            <>
              <span className="course-preview-line">
                {open ? <Glyph emoji={pageEmoji(page, course) ?? "📚"} /> : <Icon icon="lock" size={16} className="shrink-0 text-muted-foreground" />}
                <span className="course-preview-name">{label}</span>
              </span>
              <span className="course-preview-caption">{caption}</span>
            </>
          );
          return (
            <li key={page} {...ROW} className="course-preview-row" data-locked={open ? undefined : ""}>
              {open ? (
                <a
                  href={`#${page}`}
                  {...CELL}
                  className="course-preview-link"
                  onClick={(event) => {
                    if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
                    event.preventDefault();
                    props.open(page);
                  }}
                >
                  {body}
                </a>
              ) : (
                <div {...CELL} data-locked="" className="course-preview-link">{body}</div>
              )}
              {open && progress.total > 0 ? <ProgressLine value={progress.solved} max={progress.total} label={`${label}: ${caption}`} /> : null}
            </li>
          );
        })}
      </ul>
      <a
        href={`#${HOME_PAGES.quizzes}`}
        {...CELL}
        className="course-preview-more"
        onClick={(event) => {
          if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
          event.preventDefault();
          props.open(HOME_PAGES.quizzes);
        }}
      >
        {text("course.home.allTopics", { count: pages.length })}
        <Icon icon="chevron-right" size={16} />
      </a>
    </>
  );
}
