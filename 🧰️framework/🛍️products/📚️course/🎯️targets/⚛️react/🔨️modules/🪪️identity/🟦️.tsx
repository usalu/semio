/** 🪪️ What the client says of a learner and of a failure: the name a learner goes by, and the problems a refused or thrown command, a notice of the session becomes. The identity step itself is a chunk of its own ({@link ./🧾️screen/🟦️.tsx}) that only a visitor who signs up fetches.
 *
 * @see ./🧾️screen/🟦️.tsx — the identity step
 */

import { type Identity } from "@semio-tech/course";
import { REJECTION_LABELS, type CourseText } from "../🌐️i18n/🟦️.ts";
import { type Problem } from "../🪟️chrome/🟦️.tsx";
import type { CourseNotice } from "../🧭️session/🧮️state/🟦️.ts";
import type { SessionFailure } from "../🧭️session/📋️session-model/🟦️.ts";

/** 📝️ The identity a learner picked on the home card before the dialog opens, kept for the one dialog that follows: it opens at the step after the choice. Ephemeral and local to this tab. */
export const identityDraft = (() => {
  let kind: Identity["kind"] | undefined;
  return { peek: (): Identity["kind"] | undefined => kind, set: (chosen: Identity["kind"]): void => { kind = chosen; }, clear: (): void => { kind = undefined; } };
})();

/** 🏷️ How a learner is named in public: their handle, or the localized "Anonymous" with their tag — never with any
 * part of their id, which acts as their credential. A `compact` name (cards, bars, cursor labels) shortens the tag of an anonymous learner to its first four characters, without the hash sign. */
export function learnerName(identity: Identity | undefined, tag: string, text: CourseText, compact = false): string {
  return identity === undefined || identity.kind === "anonymous" ? (compact ? `${text("course.leaderboard.anonymous")} ${tag.slice(0, 4)}` : `${text("course.leaderboard.anonymous")} #${tag}`) : identity.handle;
}

/** 🚫️ A failed interactive command as a {@link Problem}: the rejection in the learner's language, the refusal with the
 * proctor's own words apart, or — for a spent allowance — what happened, that it passes by itself and when to try
 * again: the wait in whole seconds, rounded up and at least one, or "in a moment" when the proctor named none. */
export function failureProblem(failure: SessionFailure, text: CourseText): Problem {
  switch (failure.kind) {
    case "rejected":
      return { message: text(REJECTION_LABELS[failure.rejection]) };
    case "refused":
      return { message: text("course.rejection.refused"), detail: failure.detail };
    case "waiting":
      return { message: failure.retryAfterMs === undefined ? text("course.identity.signUpsSpentSoon") : text("course.identity.signUpsSpent", { seconds: Math.max(1, Math.ceil(failure.retryAfterMs / 1000)) }) };
  }
}

/** ✋️ An interactive command that threw as a {@link Problem}: cancelled by the learner, or refused for `error`. */
export function thrownProblem(error: unknown, signal: AbortSignal, text: CourseText): Problem {
  return signal.aborted ? { message: text("course.run.cancelled") } : { message: text("course.rejection.refused"), detail: error instanceof Error ? error.message : String(error) };
}

/** 📣️ A notice of the session as a {@link Problem}. */
export function noticeProblem(notice: CourseNotice, text: CourseText): Problem {
  switch (notice.kind) {
    case "rejection":
      return { message: text(REJECTION_LABELS[notice.rejection]) };
    case "refused":
      return { message: text("course.rejection.refused"), detail: notice.detail };
    case "voided":
      return { message: text("course.run.voided") };
    case "recalled":
      return { message: text("course.identity.recalled", { handle: notice.handle }) };
  }
}
