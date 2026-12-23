/** 🚦️ `change-step-condition` payload — mirrors Rust `ChangeStepCondition` (`../🦀️.rs`); `newCondition: null` shows the page always. */
import type { FormsDefinition } from "../../../📝️definition/🟦️.ts";
import type { FormExpr } from "../../../🧱️form-model/🟦️.ts";

const same = (left: unknown, right: unknown) => JSON.stringify(left, (_, value) => typeof value === "bigint" ? `${value}n` : value) === JSON.stringify(right, (_, value) => typeof value === "bigint" ? `${value}n` : value);

export interface ChangeStepCondition {
  id: string;
  newCondition: FormExpr | null;
  expected?: { value: FormExpr | null } | null;
}

/** ✏️ The definition with the page's condition set; an unknown page changes nothing. */
export function applyChangeStepCondition(definition: FormsDefinition, change: ChangeStepCondition): FormsDefinition {
  return { ...definition, steps: definition.steps.map(step => {
    if (step.id !== change.id) return step;
    if (change.expected && !same(step.condition ?? null, change.expected.value) && !same(step.condition ?? null, change.newCondition)) throw new Error("mutation.target-mismatch");
    const { condition: _condition, ...rest } = step;
    return change.newCondition === null ? rest : { ...rest, condition: change.newCondition };
  }) };
}

/** ↩️ The event that restores the condition `definition` holds. */
export function inverseChangeStepCondition(definition: FormsDefinition, change: ChangeStepCondition): ChangeStepCondition[] {
  const step = definition.steps.find(entry => entry.id === change.id);
  return step === undefined ? [] : [{ id: change.id, newCondition: step.condition ?? null, expected: { value: change.newCondition } }];
}
