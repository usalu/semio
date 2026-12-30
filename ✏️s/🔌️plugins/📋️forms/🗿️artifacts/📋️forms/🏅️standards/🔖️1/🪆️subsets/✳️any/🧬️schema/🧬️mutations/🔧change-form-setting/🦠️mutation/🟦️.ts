/** 🔧️ `change-form-setting` payload — mirrors Rust `ChangeFormSetting`: the absolute set of ONE form-level field (`value: null` clears it). */
import type { FormsDefinition, FormsResultRange, FormsSettings, FormsThanks, FormsTheme, FormsWelcome } from "../../../📝️definition/🟦️.ts";

export type FormSetting =
  | { setting: "description" | "submitLabel"; value: string | null }
  | { setting: "welcome"; value: FormsWelcome | null }
  | { setting: "thanks"; value: FormsThanks | null }
  | { setting: "showProgress" | "review" | "closed" | "showAnswers" | "shuffleQuestions" | "shuffleOptions"; value: boolean | null }
  | { setting: "opensAt" | "closesAt"; value: string | null }
  | { setting: "responseLimit"; value: number | null }
  | { setting: "results"; value: FormsResultRange[] | null }
  | { setting: "theme"; value: FormsTheme | null };
export type ChangeFormSetting = FormSetting & { expected?: FormSetting | null };

const same = (left: unknown, right: unknown) => JSON.stringify(left) === JSON.stringify(right);
const PAGE_FIELDS: readonly string[] = ["description", "welcome", "thanks", "results", "theme"];

/** 🔎️ The same field as `definition` holds it now. */
export function readFormSetting(definition: FormsDefinition, setting: FormSetting["setting"]): FormSetting {
  const owner = (PAGE_FIELDS.includes(setting) ? definition : definition.settings ?? {}) as Record<string, unknown>;
  return { setting, value: owner[setting] ?? null } as FormSetting;
}

/** ✏️ The definition with the field set; settings that hold nothing are absent. */
export function applyChangeFormSetting(definition: FormsDefinition, change: ChangeFormSetting): FormsDefinition {
  const held = readFormSetting(definition, change.setting).value;
  if (change.expected && !same(held, change.expected.value) && !same(held, change.value)) throw new Error("mutation.target-mismatch");
  const next: Record<string, unknown> = { ...definition };
  const page = PAGE_FIELDS.includes(change.setting);
  const owner: Record<string, unknown> = page ? next : { ...definition.settings };
  if (change.value === null) delete owner[change.setting];
  else owner[change.setting] = change.value;
  if (!page) {
    if (Object.keys(owner).length === 0) delete next.settings;
    else next.settings = owner as FormsSettings;
  }
  return next as unknown as FormsDefinition;
}

/** ↩️ The event that restores the value `definition` holds. */
export function inverseChangeFormSetting(definition: FormsDefinition, change: ChangeFormSetting): ChangeFormSetting[] {
  const { expected: _, ...set } = change;
  return [{ ...readFormSetting(definition, change.setting), expected: set as FormSetting }];
}
