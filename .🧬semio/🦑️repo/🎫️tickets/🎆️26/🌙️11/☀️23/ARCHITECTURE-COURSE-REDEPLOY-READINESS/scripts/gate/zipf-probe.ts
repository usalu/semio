import { readFileSync } from "node:fs";
import { quizIssues } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/📦️packages/🟦️typescript/🟦️.ts";
const quiz = JSON.parse(readFileSync("/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧫️fixtures/📉️zipf-pools/🔣️.json", "utf8"));
const task = quiz.tasks[0];
const pooled = (draw: number, distribution: unknown) => ({ ...quiz, tasks: [{ ...task, draw, pool: { ...task.pool, distribution } }] });
const cases: Record<string, unknown> = { fixture: quiz, "draw equals the slot count": pooled(12, { kind: "zipf", exponent: 1.5 }), "zero exponent": pooled(5, { kind: "zipf", exponent: 0 }), "negative exponent": pooled(5, { kind: "zipf", exponent: -1 }), "unknown kind": pooled(5, { kind: "geometric", exponent: 1 }), "missing exponent": pooled(5, { kind: "zipf" }) };
for (const [n, d] of Object.entries(cases)) console.log(n, JSON.stringify(quizIssues(d)));
