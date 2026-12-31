import { expect, it } from "vitest";
import { createToolRegistersV1, resolveUtilityActivationV1 } from "../🟦️.ts";
import fixture from "./tool-activation.json";

it("compares tool presses against the addressed app instance", () => {
  const registers = createToolRegistersV1();
  for (const owner of fixture.owners) expect(registers.forApp(owner).read()).toEqual({ value: null, generation: 0 });
  for (const step of fixture.steps) {
    const cell = registers.forApp(step.owner);
    const current = cell.read().value;
    const next = step.kind === "press" ? resolveUtilityActivationV1(current, step.toolId) : step.toolId || null;
    expect(cell.write(next, step.expectedGeneration ?? null).kind === "applied").toBe(step.accepted);
    expect(cell.read()).toEqual({ value: step.value, generation: step.generation });
  }
});
