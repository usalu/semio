/** 🗜️ A quiz as material the client fetches in pieces: an index entry (what the course lists of the quiz and the revision of its whole document) that every start needs, and the body (the tasks with their solutions) per language that only a quiz in play needs. A body of one language keeps the shape of the whole, see {@link monolingual}. The revision is that of the whole document, named by the site's build once, so no device ever hashes a quiz.
 *
 * @see ../🗣️locales/🟦️.ts — the languages of a body
 * @see ../👁️views/🟦️.ts — the course view the index entries make up
 * @see ../../🎯️targets/⚛️react/🔨️modules/🫡️deputy/🟦️.ts — the deputy that decides with bodies as they arrive */
import type { CourseQuizView, Quiz } from "../../🧬️schema/🟦️.ts";
import { fnv1a32 } from "../🎲️randomness/🟦️.ts";
import { quizView } from "../👁️views/🟦️.ts";

/** 📇️ What a device knows of a quiz before its body arrived: the course's listing of it and the revision of its whole document. */
export type QuizIndexEntry = CourseQuizView & { readonly revision: string };

/** 🔖️ The deputy's name for a quiz as the material holds it: FNV-1a of its whole JSON as 8 lowercase hex digits. It never leaves the device — the proctor names its own revisions. */
export function materialRevision(quiz: Quiz): string {
  return fnv1a32(JSON.stringify(quiz)).toString(16).padStart(8, "0");
}

/** 📇️ The index entry of `quiz`. */
export function quizIndexEntry(quiz: Quiz): QuizIndexEntry {
  return { ...quizView(quiz), revision: materialRevision(quiz) };
}
