// 🤝️ Oracle of the fixture `👯️undo-merge`: the order of events is well formed, and a reference log that keeps every edit
// reaches the same state in every order, while judging an edit once on arrival does not.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

type Step = { do: string; at?: "a" | "b"; name?: string };
type Plan = { actors: Record<"a" | "b", string>; orders: { id: string; steps: Step[] }[] };
type Event = { id: string; kind: "first" | "second" | "undo" | "redo" };

const plan: Plan = JSON.parse(readFileSync(new URL("../🧫️fixtures/👯️undo-merge/🔣️.json", import.meta.url), "utf8"));

function fold(log: Event[]): { value: number | null; outcomes: string[] } {
  const has = (kind: Event["kind"]) => log.some((event) => event.kind === kind);
  const firstApplied = has("first") && (!has("undo") || has("redo"));
  const value = firstApplied ? 5 : null;
  if (!has("second")) return { value, outcomes: [] };
  return value === null ? { value, outcomes: ["second:error"] } : { value: value + 1, outcomes: ["second:ok"] };
}

function run(steps: Step[], rejectsOnArrival: boolean): Map<string, unknown[]> {
  const logs: Record<"a" | "b", Event[]> = { a: [], b: [] };
  const sent: Record<"a" | "b", number> = { a: 0, b: 0 };
  const seen = new Map<string, unknown[]>();
  for (const step of steps) {
    if (step.do === "compare") {
      seen.set(step.name!, [fold(logs.a), fold(logs.b)]);
    } else if (step.do === "receive") {
      const from = step.at === "a" ? "b" : "a";
      for (const event of logs[from].slice(sent[from])) {
        if (logs[step.at!].some((known) => known.id === event.id)) continue;
        const refused = rejectsOnArrival && event.kind === "second" && fold([...logs[step.at!], event]).outcomes.includes("second:error");
        if (!refused) logs[step.at!].push(event);
      }
      sent[from] = logs[from].length;
    } else {
      logs[step.at!].push({ id: step.do, kind: step.do as Event["kind"] });
    }
  }
  return seen;
}

test("every order compares the same checkpoints and authors each edit once", () => {
  assert.notEqual(plan.actors.a, plan.actors.b);
  for (const order of plan.orders) {
    assert.deepEqual(order.steps.filter((step) => step.do === "compare").map((step) => step.name), ["undone", "redone"]);
    assert.deepEqual(order.steps.filter((step) => step.do === "first" || step.do === "second").map((step) => `${step.do}@${step.at}`), ["first@a", "second@b"]);
  }
});

test("keeping every edit converges in every order", () => {
  const results = plan.orders.map((order) => run(order.steps, false));
  for (const result of results) for (const [a, b] of result.values()) assert.deepEqual(a, b);
  for (const result of results) assert.deepEqual([...result], [...results[0]]);
});

test("judging an edit once on arrival diverges", () => {
  const redone = run(plan.orders[1].steps, true).get("redone")!;
  assert.notDeepEqual(redone[0], redone[1]);
});
