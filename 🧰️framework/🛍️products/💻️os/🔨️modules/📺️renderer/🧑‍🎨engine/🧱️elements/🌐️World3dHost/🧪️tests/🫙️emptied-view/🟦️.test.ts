/** 🫙️ A fitted view owes no second framing until every shape is taken away; then the next ones are framed like a first opening. */
import { expect, test } from "bun:test";
import { WORLD_AUTO_FIT_UNFITTED_V1, worldAutoFitAfterEmptyingV1, worldAutoFitAppliedV1, worldAutoFitDueV1 } from "../../⏳️fit-arrival/🟦️.ts";
import law from "../../🧫️fixtures/🫙️emptied-view.json" with { type: "json" };

test("a view is framed again only after it was emptied", () => {
  let memory = worldAutoFitAppliedV1(WORLD_AUTO_FIT_UNFITTED_V1, law.key, "whole");
  let held = law.steps[0]!.count;
  for (const step of law.steps) {
    memory = worldAutoFitAfterEmptyingV1(memory, held, step.count);
    held = step.count;
    const due = step.count > 0 ? worldAutoFitDueV1(memory, law.key, false, () => true, 0) : { phase: null, memory };
    memory = due.phase ? worldAutoFitAppliedV1(due.memory, law.key, due.phase) : due.memory;
    expect(due.phase !== null).toBe(step.framed);
  }
});
