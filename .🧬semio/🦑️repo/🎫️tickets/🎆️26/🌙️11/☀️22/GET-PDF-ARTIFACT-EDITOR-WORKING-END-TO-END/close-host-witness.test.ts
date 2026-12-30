import { test, expect } from "bun:test";
import { resolve } from "node:path";
const source = resolve(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚪️program-retirement/🟦️.ts");
const { admitProgramRetirementV1 } = await import(source);
test("host admission alone does not fence an actor generation", async () => {
  let generation = 7, sealed = false;
  const admission = await admitProgramRetirementV1({ owners: [1], signal: new AbortController().signal, current: () => true, quiesce: async () => true, seal: () => { sealed = true; return () => { sealed = false; }; }, persist: async () => {}, confirmDiscard: async () => false });
  expect(admission).not.toBeNull();
  generation++;
  expect(generation).toBe(8);
  expect(admission.current()).toBe(true);
  expect(sealed).toBe(true);
  admission.release();
  expect(sealed).toBe(false);
});
test("quiescence is sampled before sealing", async () => {
  let pending = false, observedAtSeal = false;
  const admission = await admitProgramRetirementV1({ owners: [1], signal: new AbortController().signal, current: () => true, quiesce: async () => { pending = true; return true; }, seal: () => { observedAtSeal = pending; return () => {}; }, persist: async () => {}, confirmDiscard: async () => false });
  expect(observedAtSeal).toBe(true);
  expect(admission.current()).toBe(true);
  admission.release();
});
