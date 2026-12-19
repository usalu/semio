/** 🪜️ Where the learner stands in presence terms, and what the client hands the rooms: the types and the pure functions the screens use before any room is joined, apart from the socket and the rooms themselves, which load once the client has shown its first screen. */

import { thinkingAnswer, type CursorState, type Identity, type Place, type PresencePresentation, type PresenceState, type RunView, type ThinkingAnswer, type ThinkingState, type Anchor, type Cursor } from "@semio-tech/course";
import { localized, type CourseLocale } from "../../🌐️i18n/🟦️.ts";
import { type RetryTiming } from "../../🛂️proctor/🟦️.ts";
import { HOME_PAGES, type CourseState, type CourseStep } from "../../🧭️session/🧮️state/🟦️.ts";
import type { PresenceConnect, RoomSnapshot } from "../🔌️socket/🟦️.ts";

//#region 🧭️Places
/** 🪪️ Who shares presence: the public tag and the identity of the learner on this device. */
export interface PresenceSelf {
  readonly tag: string;
  readonly identity: Identity;
}

/** 📌️ Where the learner is, and whether that place has a cursor room (its anchors are on screen). */
export interface PresencePlace {
  readonly place: Place;
  readonly room: boolean;
}

/** 📙️ The drafts of the open run on screen: its quiz and the answers per task. */
export interface PresenceDrafts {
  readonly quiz: string;
  readonly answers: Readonly<Record<string, ThinkingAnswer>>;
}

/** 📥️ What the client knows right now: the course and its quizzes, the learner (none before identification), where it
 * is, whether it is on home (which watches the rooms of every page behind the cards), the drafts of the open run on
 * screen, and whether its tab is visible. */
export interface CoursePresenceInput {
  readonly course: string | undefined;
  readonly quizzes?: readonly string[];
  readonly self: PresenceSelf | undefined;
  readonly at: PresencePlace | undefined;
  readonly home?: boolean;
  readonly homeRoute?: string;
  readonly view?: PresencePresentation;
  readonly drafts?: PresenceDrafts;
  readonly active: boolean;
}

/** 👀️ A state of a watched room: a cursor state (a page, a quiz) or a thinking state (a quiz's thinking room). */
export type WatchedState = CursorState | ThinkingState;

/** 📸️ The rooms as the client sees them: the own tag, the roster, the joined room of the place with every watched
 * room, the joined thinking room, and the scopes joined. */
export interface CoursePresenceSnapshot {
  readonly tag: string | undefined;
  readonly place?: Place;
  readonly home?: string;
  readonly roster: RoomSnapshot<PresenceState> | undefined;
  readonly room: RoomSnapshot<CursorState, WatchedState> | undefined;
  readonly thinking: RoomSnapshot<ThinkingState> | undefined;
  readonly scopes: { readonly room: string | undefined; readonly thinking: string | undefined };
}

/** ⚙️ The proctor base URL (`""` is this page's origin) and the seams: sockets, backoff bounds and jitter. */
export interface CoursePresenceOptions {
  readonly proctor: string;
  readonly connect?: PresenceConnect;
  readonly timing?: RetryTiming;
  readonly random?: () => number;
}

/** 🧵️ The scope suffix of a quiz's thinking room. */
export const THINKING_SUFFIX = "/thinking";

/** 🔌️ What the client asks of its presence: read the rooms, and share the place, the pointer, the focus and the drag. The real rooms ({@link CoursePresence}) and the stand-in that loads them ({@link LazyPresence}) both are one. */
export interface PresenceChannel {
  readonly subscribe: (listener: () => void) => () => void;
  readonly getSnapshot: () => CoursePresenceSnapshot;
  update(input: CoursePresenceInput): void;
  point(cursor: Cursor | undefined): void;
  focusOn(anchor: Anchor | undefined): void;
  drag(item: string | undefined): void;
  stop(): void;
}

/** 🪜️ Where a step is in presence terms. Home is the overview, or the page opened over it: a quiz's page is in that
 * quiz, the leaderboard, badges, learner and preferences pages are their places with cursor rooms. A run or its results is in the quiz of the run (the run on screen, with the
 * task of `task`); identity has no cursor room either. `undefined` while a run's quiz is not known yet. */
export function presencePlace(step: CourseStep, state: Pick<CourseState, "runs" | "course">, task: string | undefined): PresencePlace | undefined {
  switch (step.screen) {
    case "introduction":
      return { place: { screen: "introduction" }, room: true };
    case "identity":
      return { place: { screen: "identity" }, room: false };
    case "home":
      switch (step.page) {
        case undefined:
          return { place: { screen: "home" }, room: true };
        case HOME_PAGES.leaderboard:
          return { place: { screen: "leaderboard" }, room: true };
        case HOME_PAGES.badges:
          return { place: { screen: "badges" }, room: true };
        case HOME_PAGES.learner:
          return { place: { screen: "learner" }, room: true };
        case HOME_PAGES.preferences:
          return { place: { screen: "preferences" }, room: true };
        default:
          return state.course?.quizzes.some((quiz) => quiz.id === step.page) === true ? { place: { screen: "quiz", quiz: step.page }, room: true } : { place: { screen: "home" }, room: true };
      }
    case "run":
    case "results": {
      const quiz = state.runs[step.run]?.quiz;
      if (quiz === undefined) return undefined;
      return { place: { screen: step.screen, quiz, ...(task === undefined ? {} : { task }) }, room: true };
    }
  }
}

/** 💭️ The drafts of an open run as its learner shares them while thinking along: each answer in the form peers can read. */
export function presenceDrafts(view: RunView | undefined): PresenceDrafts | undefined {
  if (view === undefined || view.status !== "open") return undefined;
  const answers = view.sheet.tasks.flatMap((sheetTask) => {
    const answer = view.answers[sheetTask.id];
    const draft = answer === undefined ? undefined : thinkingAnswer(sheetTask, answer);
    return draft === undefined ? [] : [[sheetTask.id, draft] as const];
  });
  return { quiz: view.quiz, answers: Object.fromEntries(answers) };
}

/** 🏷️ The labels of the items of a run's sheet by id in `locale`, for what the others drag. */
export function sheetItemLabels(view: RunView | undefined, locale: CourseLocale): ((item: string) => string | undefined) | undefined {
  if (view === undefined) return undefined;
  const labels = new Map(view.sheet.tasks.flatMap((sheetTask) => sheetTask.items.map((item) => [item.id, localized(item.label, locale)] as const)));
  return (item) => labels.get(item);
}
//#endregion 🧭️Places
