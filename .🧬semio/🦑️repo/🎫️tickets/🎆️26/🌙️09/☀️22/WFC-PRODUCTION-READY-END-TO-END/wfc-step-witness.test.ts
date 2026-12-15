import { expect, test } from "bun:test";
import { incompleteStepProgress, pausedStepWitness, progressiveStepWitness } from "./wfc-step-witness.ts";

test("one scoped step must advance and remain paused", () => {
  const before = { scope: "run.1", status: "Paused", progress: "Choose candidate (3/10): 2 of 20 steps (10 %)" };
  const after = { ...before, progress: "Choose candidate (3/10): 3 of 20 steps (15 %)" };
  expect(pausedStepWitness("run.1", before, after, after)).toBe(true);
  expect(pausedStepWitness("run.1", before, after, { ...after, progress: "Choose candidate (3/10): 4 of 20 steps (20 %)" })).toBe(false);
  expect(pausedStepWitness("run.1", before, { ...after, scope: "run.2" }, after)).toBe(false);
  expect(pausedStepWitness("run.1", before, { ...after, status: "Finalized" }, after)).toBe(false);
  expect(pausedStepWitness("run.1", before, before, before)).toBe(false);
});

test("progressive paint requires distinct real images at increasing progress", () => {
  expect(progressiveStepWitness([{ progress: 2, identity: "a" }, { progress: 3, identity: "b" }])).toBe(true);
  expect(progressiveStepWitness([{ progress: 2, identity: "a" }, { progress: 3, identity: "a" }])).toBe(false);
  expect(progressiveStepWitness([{ progress: 2, identity: null }, { progress: 3, identity: "b" }])).toBe(false);
  expect(progressiveStepWitness([{ progress: 3, identity: "a" }, { progress: 2, identity: "b" }])).toBe(false);
});

test("preview samples require a public incomplete count", () => {
  expect(incompleteStepProgress({ scope: "r", status: "Paused", progress: "3 of 10" })).toBe(3);
  expect(incompleteStepProgress({ scope: "r", status: "Pausiert", progress: "Kandidat wählen (3/10): 3 von 10 Schritte (30 %)" })).toBe(3);
  expect(incompleteStepProgress({ scope: "r", status: "Paused", progress: "10 of 10" })).toBeNull();
  expect(incompleteStepProgress({ scope: "r", status: "Paused", progress: "unknown" })).toBeNull();
});
