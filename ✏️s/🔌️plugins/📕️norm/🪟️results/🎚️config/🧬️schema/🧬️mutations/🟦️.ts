import type { ChangeSelectedCheckId } from "./☑️change-selected-check-id/🟦️.ts";
import type { NormResultsWindowConfig } from "../🟦️.ts";

/** 🎚️ The closed wire vocabulary for a norm editor's local configuration. */
export type NormResultsWindowConfigMutation = { readonly ChangeSelectedCheckId: ChangeSelectedCheckId };

export function applyNormResultsWindowConfigMutation(_base: NormResultsWindowConfig, mutation: NormResultsWindowConfigMutation): NormResultsWindowConfig {
  const id = mutation.ChangeSelectedCheckId.id;
  return id === null || id === undefined ? {} : { selectedCheckId: id };
}
