import type { FormsDefinition } from "../../../../../../../🧬️schema/📝️definition/🟦️.ts";

/** 🏷️ The question grid columns, in order. */
export const QUESTION_COLUMNS = ["id", "stepId", "label", "kind", "required", "options", "rows"] as const;

const escapeText = (text: string): string => text.replace(/[\\|=]/g, "\\$&");
const optionCell = (options: readonly { value: string; label: string }[] | undefined): string =>
  (options ?? []).map(option => option.value === option.label ? escapeText(option.label) : `${escapeText(option.value)}=${escapeText(option.label)}`).join("|");

/** 📋️ The question grid rows, header first — shared by the csv and xlsx exports. */
export function questionGrid(definition: FormsDefinition): string[][] {
  return [[...QUESTION_COLUMNS], ...definition.steps.flatMap(step => step.blocks.map(block => [block.id, step.id, block.label, block.kind, block.required === undefined ? "" : String(block.required), optionCell(block.options), optionCell(block.rows)]))];
}
