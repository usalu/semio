import { describe, expect, test } from "bun:test";
import cases from "../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/🎛️functions/🧪️tests/completion-cases.json";
import { formulaCompletion } from "./formula-completion";

describe("formula completion", () => {
  for (const row of cases) test(row.value + " at " + row.caret, () => {
    expect(formulaCompletion(row.value, row.caret, row.names)).toEqual(row.expected);
  });
});
