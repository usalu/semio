/** 📚️ The architecture course as the site's material: the course, the index of the quizzes it names, and where the body of each quiz comes from.
 *
 * The material is a {@link CourseMaterialSource}: the course document and the index are imported on demand as chunks of their own, never part of the entry, so the first paint carries none of the solutions and the index (what the course lists of each quiz, with its revision) weighs next to nothing. The body of a quiz — its tasks with their solutions — is one chunk per quiz and per language, fetched when the quiz is in play, in the language the device shows; the other language is fetched when the learner switches to it. The quizzes are listed in the order of the course's paths. The release document hints the course and the index at low priority, so they are in the browser's cache by the time the client asks.
 * @see ../../🔣️.json — the course: introduction, quiz paths, badges
 * @see ../🟦️.ts — the facade the entry imports, so none of this is part of the entry
 * @see ../../🟦️.ts — the entry that hands this material to the quiz
 * @see ../../🏗️builder/🌐️vite/🗜️quiz-material/🟦️.ts — the build step that writes the index entries and the bodies
 * @see ../../🏗️builder/🌐️vite/🟦️.ts — the Vite configuration that hints the chunks
 * @see ../../🧪️tests/🧪️course/🟦️.ts — holds this module to the documents on disk
 * @see ../../../../🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🔨️modules/🫡️deputy/🟦️.ts — what decides with it */
import { mergeLocales, type Course, type Quiz } from "@semio-tech/course";
import type { CourseMaterialSource, QuizBodySource } from "@semio-tech/course-react";

type Bodies = Readonly<Record<string, () => Promise<Quiz>>>;

const fromArchitecture = (bodies: Bodies): Bodies => Object.fromEntries(Object.entries(bodies).map(([path, load]) => [path.replace(/^(?:\.\.\/)+/u, ""), load]));

const bodies: Readonly<Record<string, Bodies>> = {
  en: fromArchitecture(import.meta.glob<Quiz>("../../../**/❓️quiz/🔣️.json", { query: "?quiz-body=en", import: "default" })),
  de: fromArchitecture(import.meta.glob<Quiz>("../../../**/❓️quiz/🔣️.json", { query: "?quiz-body=de", import: "default" })),
};

/** 🌐️ The languages the quiz bodies come in. */
export const ARCHITECTURE_COURSE_LOCALES: readonly string[] = Object.keys(bodies);

function pathOf(course: Course, quiz: string, paths: Readonly<Record<string, { readonly id: string }>>): string {
  const found = course.quizzes.map((path) => path.replace(/^(?:\.\.\/)+/u, "")).find((path) => paths[path]?.id === quiz);
  if (found === undefined) throw new Error(`The course names no quiz ${quiz}.`);
  return found;
}

/** 📥️ Fetches the course and the index of the quizzes it names in parallel, and settles with them in course order; a body is fetched by {@link CourseMaterialSource}'s `body`. */
export const loadPiecedMaterial: CourseMaterialSource = async () => {
  const [course, { default: index }] = await Promise.all([import("../../🔣️.json").then((module) => module.default as unknown as Course), import("../🗜️index/🟦️.ts")]);
  const body: QuizBodySource = async (quiz, locales, signal) => {
    const path = pathOf(course, quiz, index);
    const [first, ...others] = await Promise.all(locales.map(async (locale) => {
      signal.throwIfAborted();
      const load = bodies[locale]?.[path];
      if (load === undefined) throw new Error(`No body of quiz ${quiz} in ${locale}.`);
      return load();
    }));
    return others.reduce((merged, other) => mergeLocales(merged, other, ARCHITECTURE_COURSE_LOCALES), first!);
  };
  return { course, quizzes: course.quizzes.map((path) => index[path.replace(/^(?:\.\.\/)+/u, "")]!), locales: ARCHITECTURE_COURSE_LOCALES, body };
};
