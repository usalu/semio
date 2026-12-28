import { expect, it } from "vitest";
import { initialWindowUtilityWrites } from "../../🟦️.ts";
import law from "../🧫️fixtures/🔣️.json" with { type: "json" };

it.each(law.cases)("admits only the addressed window on $id", row => {
  const windows = [{ id: row.windowId, windowKindId: "view" }];
  const kinds = [{ id: "view", utilities: row.utilityIds, initialUtilityId: row.initialUtilityId ?? undefined }];
  const writes = initialWindowUtilityWrites(windows, kinds, row.activeUtilityByWindowId as Record<string, string | null>, row.activeToolId);
  expect(writes).toEqual(row.expected.write ? [{ windowId: row.windowId, utilityId: row.expected.utilityId }] : []);
});
