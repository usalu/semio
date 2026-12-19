/** 👁️ Show-mode vectors, independently judged by Ajv's numeric and null assertions on the unlock chain of every id. */
import Ajv from "ajv";
import { describe, expect, it } from "vitest";
import { courseVisibility, pageVisibility, shownCourse, showMode, type CourseView } from "../../📦️packages/🟦️typescript/🟦️.ts";
import vectors from "../🧫️fixtures/👁️show-modes/🔣️.json";

type Compact = (typeof vectors.vectors)[number]["course"];

function courseOf(compact: Compact): CourseView {
  const text = { en: "x", de: "x" };
  return {
    id: "show",
    title: text,
    introduction: { title: text, paragraphs: [] },
    badges: [],
    unlocks: compact.unlocks,
    topics: compact.topics.map((topic) => ({ ...topic, emoji: "📚", title: text })),
    quizzes: compact.quizzes.map((quiz) => ({ id: quiz.id, emoji: "📚", title: text, description: text, tasks: quiz.tasks.map((id) => ({ id, kind: "classification", title: text })) })),
    assignments: compact.assignments.map(({ id, topic }) => ({ id, topic, emoji: "📝", title: text, description: text, documents: {} })),
    clips: compact.clips.map(({ id, topic, hosted }) => ({ id, topic, emoji: "🎬", title: text, description: text, poster: { file: "x.png" }, ...(hosted ? { urls: { en: "https://example.org" } } : {}) })),
  } as unknown as CourseView;
}

function chains(compact: Compact): Record<string, string[]> {
  const topicOf = (id: string): string | undefined => compact.topics.find((topic) => topic.quizzes.includes(id))?.id;
  const entries: [string, string[]][] = [
    ...compact.topics.map((topic): [string, string[]] => [topic.id, [topic.id]]),
    ...compact.quizzes.flatMap((quiz): [string, string[]][] => [[quiz.id, [topicOf(quiz.id) ?? "", quiz.id]], ...quiz.tasks.map((task): [string, string[]] => [`${quiz.id}/${task}`, [topicOf(quiz.id) ?? "", quiz.id, `${quiz.id}/${task}`]])]),
    ...[...compact.assignments, ...compact.clips].map((item): [string, string[]] => [item.id, [item.topic, item.id]]),
  ];
  return Object.fromEntries(entries);
}

describe("show modes", () => {
  for (const row of vectors.values) it(`reads ${JSON.stringify(row.show)} as ${row.mode}`, () => expect(showMode(row.show)).toBe(row.mode));

  for (const vector of vectors.vectors) describe(vector.name, () => {
    const course = courseOf(vector.course);
    for (const mode of ["normal", "peak", "everything"] as const) it(mode, () => {
      expect(courseVisibility(course, vector.at, mode)).toEqual(vector.expect[mode]);
    });

    it("hides, previews or opens by the same unlock chains an independent validator accepts", () => {
      const released = new Ajv().compile({ type: "array", items: { type: "integer", minimum: 0, maximum: vector.at } });
      const unlocks = vector.course.unlocks as Record<string, number | null>;
      for (const [id, chain] of Object.entries(chains(vector.course))) {
        const relevant = chain.flatMap((key) => (Object.hasOwn(unlocks, key) ? [unlocks[key]] : []));
        expect(vector.expect.normal.open.includes(id)).toBe(released(relevant));
        expect(vector.expect.peak.open.includes(id)).toBe(released(relevant));
      }
    });

    it("lists in the normal mode exactly the open ids and keeps the same course when nothing is hidden", () => {
      const shown = shownCourse(course, vector.at, "normal");
      const listed = [...(shown.topics ?? []).map((topic) => topic.id), ...shown.quizzes.flatMap((quiz) => [quiz.id, ...quiz.tasks.map((task) => `${quiz.id}/${task.id}`)]), ...(shown.assignments ?? []).map((item) => item.id), ...(shown.clips ?? []).map((item) => item.id)];
      expect(listed.sort()).toEqual([...vector.expect.normal.open]);
      expect(shownCourse(course, vector.at, "peak")).toBe(course);
      expect(shownCourse(course, vector.at, "everything")).toBe(course);
      if (vector.expect.peak.locked.length === 0) expect(shown).toBe(course);
      expect(pageVisibility(course, "no-such-page", vector.at, "normal")).toBe("open");
    });
  });
});
