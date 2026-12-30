/** 🪟️ Pane folds read back per window and pane, equal to the same writes made with lodash. */
import set from "lodash/set";
import { describe, expect, it } from "vitest";
import { paneFoldedV1, withPaneFoldedV1, type KeptPaneV1 } from "../🟦️.ts";
import fixture from "./🔣️.json";

describe("pane folds", () => {
  it.each(fixture.cases)("$id", ({ steps, window, pane, folded }) => {
    let state: ReturnType<typeof withPaneFoldedV1> | null = null;
    const oracle = { version: 1, windows: {} };
    for (const [windowId, part, value] of steps as unknown as readonly [string, KeptPaneV1, boolean][]) {
      state = withPaneFoldedV1(state, windowId, part, value);
      set(oracle, ["windows", windowId, part, "folded"], value);
    }
    expect(paneFoldedV1(state, window, pane as KeptPaneV1) ?? null).toBe(folded);
    expect(state ?? { version: 1, windows: {} }).toEqual(oracle);
  });
});
