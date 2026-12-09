/** 🎬️ Adapter of the clips case: the owned validator and the learner projection of `@semio-tech/course` as the subject, ajv reading the normative schema as the oracle.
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

const SAMPLES = "shared://🎬️clips/🔣️.json";
const ROOT_PAGES = ["quizzes", "assignments", "clips", "board"];
const NAMES = ["sample", "sample-topic", ...ROOT_PAGES];

type Json = Record<string, unknown>;
type Sample = { readonly case: string; readonly remove?: string; readonly replace?: string; readonly value?: unknown };
type Samples = { readonly valid: readonly Json[]; readonly invalid: readonly Sample[] };

const quiz = { schema: "semio.quiz/v1", id: "sample", emoji: "📐", title: { en: "Sample", de: "Beispiel" }, description: { en: "Sample", de: "Beispiel" }, tasks: [] } as unknown as Quiz;
const assignment = { id: "sample-clip", topic: "sample-topic", emoji: "📝", title: quiz.title, description: quiz.title, documents: { en: { namespace: "course", id: "a-en", file: "a-en.pdf", producer: "@teaching/course:build-a-en" }, de: { namespace: "course", id: "a-de", file: "a-de.pdf", producer: "@teaching/course:build-a-de" } } };

/** 🧫️ The committed samples. */
function samples(ctx: AdapterContext): Samples {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(SAMPLES))) as Samples;
}

/** 📚️ A course of one topic holding the given clips and, where given, further members. */
function course(clips: readonly unknown[], extra: Json = {}): Json {
  return { schema: "semio.course/v1", id: "sample-course", title: quiz.title, introduction: { title: quiz.title, paragraphs: [quiz.title] }, quizzes: ["sample.json"], topics: [{ id: "sample-topic", emoji: "📐", title: quiz.title, quizzes: ["sample"] }], badges: [], clips, ...extra };
}

/** 🧬️ The hosted clip with one JSON pointer replaced or removed. */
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

/** 🚫️ The courses of the committed rule cases: an unknown topic and a repeated clip. */
function ruleCases(committed: Samples): Record<string, Json> {
  const [first] = committed.valid;
  return { "unknown topic": course([{ ...first, topic: "unknown" }]), "duplicate clip": course([first, first]) };
}

/** 📍️ The courses that name a clip or an assignment like another page. */
function addressCases(committed: Samples): Record<string, Json> {
  const [first] = committed.valid;
  return {
    ...Object.fromEntries(NAMES.map((id) => [`clip named ${id}`, course([{ ...first, id }])])),
    "assignment named like the clip": course([first], { assignments: [assignment] }),
    "assignment of its own name": course([first], { assignments: [{ ...assignment, id: "sample-assignment" }] }),
  };
}

/** 🧮️ Whether a course keeps the rules of the design that no schema states: every clip names a topic of the course and every page has one address. */
function restated(document: Json): boolean {
  const topics = ((document.topics ?? []) as readonly { readonly id: string }[]).map((topic) => topic.id);
  const clips = (document.clips ?? []) as readonly { readonly id: string; readonly topic?: string }[];
  const assignments = (document.assignments ?? []) as readonly { readonly id: string }[];
  const pages = ["sample", ...topics, ...ROOT_PAGES, ...assignments.map((entry) => entry.id), ...clips.map((entry) => entry.id)];
  return clips.every((clip) => clip.topic === undefined || topics.includes(clip.topic)) && new Set(pages).size === pages.length;
}

/** 🧪️ Ajv over the normative contract: a validator of the course schema and one that drops what the schema does not name. */
function engines(): { readonly accepts: (document: unknown) => boolean; readonly cleaned: (clip: unknown) => unknown } {
  const contract = JSON.parse(readFileSync(new URL("../../🧬️schema/🔣️.json", import.meta.url), "utf8")) as { readonly $defs: Json };
  const compile = (name: string, options: object) => new Ajv({ strict: false, ...options }).compile({ $ref: `#/$defs/${name}`, $defs: contract.$defs });
  const whole = compile("Course", {});
  const clip = compile("Clip", { removeAdditional: "all" });
  return {
    accepts: (document) => whole(document) as boolean,
    cleaned: (value) => {
      const copy = structuredClone(value);
      clip(copy);
      return copy;
    },
  };
}

/** 🏷️ The verdict of the owned validator on each named course. */
function judged(cases: Record<string, Json>): Record<string, unknown> {
  return Object.fromEntries(Object.entries(cases).map(([name, document]) => [name, { accepted: courseIssues(document, [quiz]).length === 0 }]));
}

/** 🏷️ The verdict of the schema and the restated rules on each named course. */
function reference(cases: Record<string, Json>, rules: boolean): Record<string, unknown> {
  const ajv = engines();
  return Object.fromEntries(Object.entries(cases).map(([name, document]) => [name, { accepted: ajv.accepts(document) && (!rules || restated(document)) }]));
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "hosting-added-later": {
      subject: (ctx) => ({
        projection: Object.fromEntries(
          samples(ctx).valid.map((clip) => {
            const document = course([clip]);
            const view = courseView(document as unknown as Course, [quiz]);
            return [clip.id as string, { accepted: courseIssues(document, [quiz]).length === 0 && courseViewIssues(view).length === 0, view: view.clips }];
          }),
        ),
      }),
      oracle: (ctx) => {
        const ajv = engines();
        return { projection: Object.fromEntries(samples(ctx).valid.map((clip) => [clip.id as string, { accepted: ajv.accepts(course([clip])), view: [ajv.cleaned(clip)] }])) };
      },
    },
    "bounded-and-safe": {
      subject: (ctx) => {
        const committed = samples(ctx);
        return { projection: judged(Object.fromEntries(committed.invalid.map((sample) => [sample.case, course([broken(committed.valid[1]!, sample)])]))) };
      },
      oracle: (ctx) => {
        const committed = samples(ctx);
        return { projection: reference(Object.fromEntries(committed.invalid.map((sample) => [sample.case, course([broken(committed.valid[1]!, sample)])])), false) };
      },
    },
    "unknown-topic-and-duplicates": {
      subject: (ctx) => ({ projection: judged(ruleCases(samples(ctx))) }),
      oracle: (ctx) => ({ projection: reference(ruleCases(samples(ctx)), true) }),
    },
    "one-address-per-page": {
      subject: (ctx) => ({ projection: judged(addressCases(samples(ctx))) }),
      oracle: (ctx) => ({ projection: reference(addressCases(samples(ctx)), true) }),
    },
  },
});
