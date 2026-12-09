import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/🗜️tree-value-controls/🔣️.json";
import { resolveTreeValueControls, TREE_VALUE_INPUT_MIN_PX, type TreeValueControlsCase } from "../../🧱️elements/🌳️Tree/🗜️value-controls/🟦️.ts";

/** 🗜️ LAW: controls in a tree row's value column degrade gracefully — buttons collapse to icon cells before an input shrinks below its minimum. Rust twin: `🗜️tree-value-controls/🦀️.rs`. */
describe("tree value controls", () => {
  it("keeps the input minimum the fixture was pinned against", () => {
    expect(TREE_VALUE_INPUT_MIN_PX).toBe(fixture.inputMinPx);
  });
  for (const entry of fixture.cases as readonly TreeValueControlsCase[]) {
    it(entry.name, () => {
      const presentation = resolveTreeValueControls(entry.columnWidthPx, entry.controls, entry.gapPx, entry.labels);
      expect(presentation.captionsVisible).toBe(entry.expect.captionsVisible);
      if (entry.expect.inputWidthPx === null) expect(presentation.inputWidthPx).toBeNull();
      else expect(presentation.inputWidthPx).toBeCloseTo(entry.expect.inputWidthPx, 3);
      if (presentation.inputWidthPx !== null) expect(presentation.inputWidthPx).toBeGreaterThanOrEqual(TREE_VALUE_INPUT_MIN_PX);
    });
  }
});
