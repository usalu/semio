/** 📝️ Adapter of the assignments case: the owned validator and the learner projection of `@semio-tech/course` as the subject, ajv reading the normative schema as the oracle.
 *
 * @see ./🥒️.feature
 * @see ../../🔨️modules/✅️validation/🟦️.ts
 * @see https://ajv.js.org/
 */
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { courseIssues, courseViewIssues } from "../../🔨️modules/✅️validation/🟦️.ts";
import { courseView } from "../../🔨️modules/👁️views/🟦️.ts";
import type { Course, Quiz } from "../../🧬️schema/🟦️.ts";

const SAMPLES = "shared://📝️assignments/🔣️.json";
const ROOT_PAGES = ["quizzes", "assignments", "clips", "board"];

type Json = Record<string, unknown>;
type Sample = { readonly case: string; readonly remove?: string; readonly replace?: string; readonly value?: unknown };
type Samples = { readonly valid: readonly Json[]; readonly invalid: readonly Sample[] };

const quiz = { schema: "semio.quiz/v1", id: "sample", emoji: "📐", title: { en: "Sample", de: "Beispiel" }, description: { en: "Sample", de: "Beispiel" }, tasks: [] } as unknown as Quiz;

/** 🧫️ The committed samples. */
function samples(ctx: AdapterContext): Samples {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(SAMPLES))) as Samples;
}

/** 📚️ A course of one topic holding the given assignments. */
function course(assignments: readonly unknown[]): Json {
  return { schema: "semio.course/v1", id: "sample-course", title: quiz.title, introduction: { title: quiz.title, paragraphs: [quiz.title] }, quizzes: ["sample.json"], topics: [{ id: "sample-topic", emoji: "📐", title: quiz.title, quizzes: ["sample"] }], badges: [], assignments };
}

/** 🧬️ The first valid assignment with one JSON pointer replaced or removed. */
function broken(base: Json, sample: Sample): Json {
  const document = structuredClone(base);
  const pointer = (sample.remove ?? sample.replace)!.split("/").slice(1);
  const key = pointer.pop()!;
  let parent: Json = document;
  for (const segment of pointer) parent = parent[segment] as Json;
  if (sample.remove !== undefined) delete parent[key];
  else parent[key] = sample.value;
  return document;
}

/** 🚫️ The courses of the committed rule cases: an unknown topic and a repeated assignment. */
function ruleCases(committed: Samples): Record<string, Json> {
  const [first] = committed.valid;
  return { "unknown topic": course([{ ...first, topic: "unknown" }]), "duplicate assignment": course([first, first]) };
}

/** 🧮️ Whether a course keeps the rules of the design that no schema states: every assignment names a topic of the course and every page has one address. */
function restated(document: Json): boolean {
  const topics = ((document.topics ?? []) as readonly { readonly id: string }[]).map((topic) => topic.id);
  const assignments = (document.assignments ?? []) as readonly { readonly id: string; readonly topic?: string }[];
  const pages = ["sample", ...topics, ...ROOT_PAGES, ...assignments.map((assignment) => assignment.id)];
  return assignments.every((assignment) => assignment.topic === undefined || topics.includes(assignment.topic)) && new Set(pages).size === pages.length;
}

/** 🧪️ Ajv over the normative contract: a validator of the course schema and one that drops what the schema does not name. */
function engines(): { readonly accepts: (document: unknown) => boolean; readonly cleaned: (assignment: unknown) => unknown } {
  const contract = JSON.parse(readFileSync(new URL("../../🧬️schema/🔣️.json", import.meta.url), "utf8")) as { readonly $defs: Json };
  const compile = (name: string, options: object) => new Ajv({ strict: false, ...options }).compile({ $ref: `#/$defs/${name}`, $defs: contract.$defs });
  const course = compile("Course", {});
  const assignment = compile("Assignment", { removeAdditional: "all" });
  return {
    accepts: (document) => course(document) as boolean,
    cleaned: (value) => {
      const copy = structuredClone(value);
      assignment(copy);
      return copy;
    },
  };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "localized-assignments": {
      subject: (ctx) => ({
        projection: Object.fromEntries(
          samples(ctx).valid.map((assignment) => {
            const document = course([assignment]);
            const view = courseView(document as unknown as Course, [quiz]);
            return [assignment.id as string, { accepted: courseIssues(document, [quiz]).length === 0 && courseViewIssues(view).length === 0, view: view.assignments }];
          }),
        ),
      }),
      oracle: (ctx) => {
        const ajv = engines();
        return { projection: Object.fromEntries(samples(ctx).valid.map((assignment) => [assignment.id as string, { accepted: ajv.accepts(course([assignment])), view: [ajv.cleaned(assignment)] }])) };
      },
    },
    "bounded-and-safe": {
      subject: (ctx) => {
        const committed = samples(ctx);
        return { projection: Object.fromEntries(committed.invalid.map((sample) => [sample.case, { accepted: courseIssues(course([broken(committed.valid[0]!, sample)]), [quiz]).length === 0 }])) };
      },
      oracle: (ctx) => {
        const committed = samples(ctx);
        const ajv = engines();
        return { projection: Object.fromEntries(committed.invalid.map((sample) => [sample.case, { accepted: ajv.accepts(course([broken(committed.valid[0]!, sample)])) }])) };
      },
    },
    "unknown-topic-and-duplicates": {
      subject: (ctx) => ({ projection: Object.fromEntries(Object.entries(ruleCases(samples(ctx))).map(([name, document]) => [name, { accepted: courseIssues(document, [quiz]).length === 0 }])) }),
      oracle: (ctx) => {
        const ajv = engines();
        return { projection: Object.fromEntries(Object.entries(ruleCases(samples(ctx))).map(([name, document]) => [name, { accepted: ajv.accepts(document) && restated(document) }])) };
      },
    },
  },
});
