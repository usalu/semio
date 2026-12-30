import { expect, test } from "bun:test";
import { findIndex, sortBy } from "lodash";
import rows from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/relationship-owner-selection.json";

test("workbook owner selection matches independently sorted package paths", () => {
  for (const { owners, owner, index } of rows) {
    const found = findIndex(sortBy(owners), entry => entry === owner);
    expect(found < 0 ? null : found).toBe(index);
  }
});
