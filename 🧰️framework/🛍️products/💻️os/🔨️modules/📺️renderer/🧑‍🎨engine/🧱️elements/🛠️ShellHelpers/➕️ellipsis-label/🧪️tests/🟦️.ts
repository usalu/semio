/** ➕️ A command that opens a form ends in exactly one ellipsis, and the framework names its own command categories in both languages; `lodash` trims independently. */
import { COMMAND_CATEGORY_LABELS_V1 } from "@semio-tech/framework";
import trimEnd from "lodash/trimEnd";
import { describe, expect, it } from "vitest";
import { ellipsisLabelV1 } from "../🟦️.ts";
import fixture from "./🔣️.json";

describe("ellipsis label", () => {
  for (const { label, expected } of fixture.cases) {
    it(label, () => {
      expect(ellipsisLabelV1(label)).toBe(expected);
      expect(trimEnd(ellipsisLabelV1(label), ".…")).toBe(trimEnd(label, ".…"));
    });
  }
});

describe("command category names", () => {
  for (const { id, en, de } of fixture.categories) it(id, () => expect(COMMAND_CATEGORY_LABELS_V1[id]).toEqual({ en, de }));
});
