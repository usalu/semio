/** 📉️ Subject adapter of the zipf-pools case: `@semio-tech/course` validates a distribution over pool slots and deals sheets by the Zipf weights of the ranks.
 *
 * @see ./🥒️.feature
 * @see ../../🔨️modules/🃏️sheet/🟦️.ts
 */
import { deepStrictEqual } from "node:assert/strict";
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { CHALLENGES, type Quiz, quizIssues, runSeed, sheetOf } from "../../📦️packages/🟦️typescript/🟦️.ts";

const QUIZ = "shared://📉️zipf-pools/🔣️.json";
const SELECTIONS = "shared://📉️zipf-pools/🧾️expected.json";
const DEALS = 6000;
const DRAWN = 5;

/** 🧫️ A committed document. */
function committed<T>(ctx: AdapterContext, uri: string): T {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(uri))) as T;
}

/** 🎲️ The ids of the items dealt for a seed. */
function dealt(quiz: Quiz, seed: number, challenge: (typeof CHALLENGES)[number] = "medium"): string[] {
  return sheetOf(quiz, seed, challenge).tasks[0]!.items.map((item) => item.id);
}

/** 🧩️ The slot an item belongs to. */
function slotOf(quiz: Quiz, id: string): number {
  return quiz.tasks[0]!.pool!.slots.findIndex((slot) => slot.includes(id));
}

/** 🧮️ How often each slot is drawn over the seeded sheets, and how often the items of the lowest third and of the top decile are dealt. */
function tally(quiz: Quiz): { readonly slots: number[]; readonly low: number; readonly top: number; readonly dealt: number } {
  const task = quiz.tasks[0]!;
  const values = new Map(task.items.map((item) => [item.id, (item as { value: number }).value]));
  const ordered = [...values.values()].sort((left, right) => left - right);
  const lowerThird = ordered[Math.floor(ordered.length / 3) - 1]!;
  const topDecile = ordered[ordered.length - Math.round(ordered.length / 10)]!;
  const slots = task.pool!.slots.map(() => 0);
  let low = 0;
  let top = 0;
  for (let index = 0; index < DEALS; index++)
    for (const id of dealt(quiz, runSeed("deal-" + index))) {
      slots[slotOf(quiz, id)]!++;
      low += values.get(id)! <= lowerThird ? 1 : 0;
      top += values.get(id)! >= topDecile ? 1 : 0;
    }
  return { slots, low, top, dealt: DEALS * DRAWN };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "fixture-and-distribution": {
      subject: (ctx) => {
        const quiz = committed<Quiz>(ctx, QUIZ);
        const task = quiz.tasks[0]!;
        const pooled = (draw: number, distribution: unknown) => ({ ...quiz, tasks: [{ ...task, draw, pool: { ...task.pool!, distribution } }] });
        const cases: Record<string, unknown> = {
          fixture: quiz,
          "draw equals the slot count": pooled(12, { kind: "zipf", exponent: 1.5 }),
          "zero exponent": pooled(5, { kind: "zipf", exponent: 0 }),
          "negative exponent": pooled(5, { kind: "zipf", exponent: -1 }),
          "unknown kind": pooled(5, { kind: "geometric", exponent: 1 }),
          "missing exponent": pooled(5, { kind: "zipf" }),
        };
        return { projection: Object.fromEntries(Object.entries(cases).map(([name, document]) => [name, { accepted: quizIssues(document).length === 0, drawReported: quizIssues(document).some((issue) => issue.path === "/tasks/0/draw") }])) };
      },
    },
    "deterministic-deals": {
      subject: (ctx) => {
        const quiz = committed<Quiz>(ctx, QUIZ);
        return {
          projection: Object.fromEntries(
            Array.from({ length: 200 }, (_, index) => {
              const ids = dealt(quiz, runSeed("deal-" + index));
              deepStrictEqual(ids, dealt(quiz, runSeed("deal-" + index)));
              return [String(index), { items: [...ids].sort(), slots: ids.map((id) => slotOf(quiz, id)).sort((left, right) => left - right) }];
            }),
          ),
        };
      },
    },
    "committed-selections": {
      subject: (ctx) => {
        const quiz = committed<Quiz>(ctx, QUIZ);
        const vectors = committed<readonly { readonly seed: number }[]>(ctx, SELECTIONS);
        return { projection: Object.fromEntries(vectors.map((vector) => [String(vector.seed), Object.fromEntries(CHALLENGES.map((challenge) => [challenge, dealt(quiz, vector.seed, challenge).sort()]))])) };
      },
    },
    "small-magnitudes-dominate": {
      subject: (ctx) => {
        const { low, top, dealt: total } = tally(committed<Quiz>(ctx, QUIZ));
        return { projection: { low, top, dealt: total } };
      },
    },
    "exact-inclusion": {
      subject: (ctx) => ({ projection: { included: tally(committed<Quiz>(ctx, QUIZ)).slots } }),
    },
  },
});
