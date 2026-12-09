/** 🧺️ Subject adapter of the balanced-pools case: `@semio-tech/course` validates pooled tasks, deals sheets in rotation and seeds pooled runs.
 *
 * @see ./🥒️.feature
 * @see ../../🔨️modules/🃏️sheet/🟦️.ts
 */
import { deepStrictEqual } from "node:assert/strict";
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { CHALLENGES, DEFAULT_LIMITS, type Course, type Event, type Quiz, decideLearner, emptyLearnerState, evolveLearner, quizIssues, runSeed, sheetOf } from "../../📦️packages/🟦️typescript/🟦️.ts";

const QUIZ = "shared://🧺️balanced-pools/🔣️.json";
const TIMING = "shared://🧺️balanced-pools/🩺️validation.json";
const SELECTIONS = "shared://🧺️balanced-pools/🧾️expected.json";
const HIGH = 123 << 16;

/** 🧫️ A committed document. */
function committed<T>(ctx: AdapterContext, uri: string): T {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(uri))) as T;
}

/** 🧺️ The ids of the items of the first task of a sheet, in a stable order. */
function dealt(quiz: Quiz, seed: number, challenge: (typeof CHALLENGES)[number]): string[] {
  return sheetOf(quiz, seed, challenge).tasks[0]!.items.map((item) => item.id).sort();
}

/** 📚️ A course that holds the quiz. */
function courseOf(): Course {
  return { schema: "semio.course/v1", id: "test", title: { en: "Test", de: "Test" }, introduction: { title: { en: "Test", de: "Test" }, paragraphs: [{ en: "Test", de: "Test" }] }, quizzes: ["quiz.json"], badges: [] };
}

/** 🏃️ A learner who starts runs of the quiz: the decision of one start and the state after it. */
function starter(quiz: Quiz, learner: string) {
  const course = courseOf();
  const registered: Event = { type: "learner-registered", learner, identity: { kind: "anonymous" }, at: 1 };
  const context = (now: number) => ({ now, course, quizzes: { [quiz.id]: { quiz, revision: "b".repeat(64) } }, limits: DEFAULT_LIMITS });
  return { registered, context, state: evolveLearner(emptyLearnerState(learner), registered) };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "pooled-timing": {
      subject: (ctx) => {
        const quiz = committed<Quiz>(ctx, QUIZ);
        const vectors = committed<readonly { readonly id: string; readonly seconds: number }[]>(ctx, TIMING);
        return { projection: Object.fromEntries(vectors.map((vector) => [vector.id, quizIssues({ ...quiz, tasks: [{ ...quiz.tasks[0]!, pool: { ...quiz.tasks[0]!.pool!, seconds: vector.seconds } }] })])) };
      },
    },
    rotation: {
      subject: (ctx) => {
        const quiz = committed<Quiz>(ctx, QUIZ);
        return {
          projection: Object.fromEntries(
            CHALLENGES.map((challenge) => [
              challenge,
              Array.from({ length: 8 }, (_, attempt) => ({ attempt, items: dealt(quiz, HIGH | attempt, challenge), seconds: sheetOf(quiz, HIGH | attempt, challenge).tasks[0]!.seconds ?? null })),
            ]),
          ),
        };
      },
    },
    "committed-selections": {
      subject: (ctx) => {
        const quiz = committed<Quiz>(ctx, QUIZ);
        const vectors = committed<readonly { readonly seed: number }[]>(ctx, SELECTIONS);
        return { projection: Object.fromEntries(vectors.map((vector) => [String(vector.seed), Object.fromEntries(CHALLENGES.map((challenge) => [challenge, dealt(quiz, vector.seed, challenge)]))])) };
      },
    },
    "replacement-runs": {
      subject: (ctx) => {
        const quiz = committed<Quiz>(ctx, QUIZ);
        const learner = "a".repeat(32);
        const { registered, context, state: first } = starter(quiz, learner);
        const events: Event[] = [registered];
        let state = first;
        const starts: { seed: number; challenge: string; items: string[] }[] = [];
        for (let attempt = 0; attempt < 4; attempt++) {
          const decision = decideLearner(state, { type: "start-run", id: (attempt + 1).toString(16).padStart(32, "0"), learner, run: (attempt + 100).toString(16).padStart(32, "0"), quiz: quiz.id, challenge: attempt % 2 === 0 ? "medium" : "hard", at: attempt + 2 }, context(attempt + 2));
          if ("rejection" in decision) throw new Error(decision.rejection);
          events.push(...decision.events);
          state = decision.events.reduce(evolveLearner, state);
          const run = state.runs.at(-1)!;
          starts.push({ seed: run.seed >>> 0, challenge: run.challenge, items: dealt(quiz, run.seed, run.challenge) });
        }
        deepStrictEqual((JSON.parse(JSON.stringify(events)) as Event[]).reduce(evolveLearner, emptyLearnerState(learner)), state);
        return { projection: { runs: starts.map((start, index) => ({ ...start, status: state.runs[index]!.status })) } };
      },
    },
    "delivered-draw": {
      subject: (ctx) => {
        const quiz = committed<Quiz>(ctx, QUIZ);
        const drawn = "b".repeat(32);
        const holder = "c".repeat(32);
        const { context, state } = starter(quiz, holder);
        const decision = decideLearner(state, { type: "start-run", id: "1".padStart(32, "0"), learner: holder, origin: drawn, run: "2".padStart(32, "0"), quiz: quiz.id, challenge: "medium", at: 2 }, context(2));
        if ("rejection" in decision) throw new Error(decision.rejection);
        const started = decision.events.find((event) => event.type === "run-started" && event.run === "2".padStart(32, "0"));
        if (started?.type !== "run-started") throw new Error("the run did not start");
        return { projection: { high: started.seed >>> 16, ofHolder: started.seed >>> 16 === runSeed(holder + ":" + quiz.id) >>> 16 } };
      },
    },
    "slot-membership": {
      subject: (ctx) => {
        const quiz = committed<Quiz>(ctx, QUIZ);
        const pooled = (slots: readonly (readonly string[])[]) => ({ ...quiz, tasks: [{ ...quiz.tasks[0]!, pool: { seconds: 300, slots } }] });
        const cases: Record<string, unknown> = { fixture: quiz, "repeated item": pooled([["tiny-a"], ["tiny-a"]]), "unknown item": pooled([["ghost"], ["large-a"]]), "item left out": pooled([["tiny-a"], ["large-a"]]) };
        return { projection: Object.fromEntries(Object.entries(cases).map(([name, document]) => [name, { accepted: quizIssues(document).length === 0 }])) };
      },
    },
  },
});
