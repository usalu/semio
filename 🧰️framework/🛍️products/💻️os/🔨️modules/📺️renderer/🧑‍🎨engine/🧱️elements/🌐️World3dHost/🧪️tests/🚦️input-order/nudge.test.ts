/** 🐾️ Arrow keys move the selection by the grid step, Shift by ten, and a run of them is one edit. */
import { describe, expect, it, vi } from "vitest";
import { createNudgeBurstV1, editorBindsKeyV1, worldNudgeDeltaV1, worldKeyboardEligibleV1 } from "../../⌨️keyboard/🟦️.ts";

import cases from "./nudge-arbitration.json";

describe("nudge", () => {
  it("steps along the ground axes", () => {
    expect(["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "a"].map((key) => worldNudgeDeltaV1(key, false, 0.5))).toEqual([[-0.5, 0, 0], [0.5, 0, 0], [0, 0.5, 0], [0, -0.5, 0], null]);
    expect(worldNudgeDeltaV1("ArrowRight", true)).toEqual([10, 0, 0]);
  });

  it("sends a burst once", () => {
    vi.useFakeTimers();
    const sent: unknown[] = [];
    const burst = createNudgeBurstV1<string>((target, delta) => sent.push([target, delta]));
    for (let i = 0; i < 3; i++) {
      burst.add("box", [1, 0, 0]);
      vi.advanceTimersByTime(100);
    }
    vi.advanceTimersByTime(400);
    burst.add("box", [1, 0, 0]);
    burst.add("other", [0, 1, 0]);
    burst.flush();
    burst.add("other", [10, 0, 0]);
    burst.cancel();
    vi.advanceTimersByTime(400);
    expect(sent).toEqual([["box", [3, 0, 0]], ["box", [1, 0, 0]], ["other", [0, 1, 0]]]);
    vi.useRealTimers();
  });
});

it("does not nudge for a bound, consumed or composing arrow", () => {
  for (const row of cases) expect(worldKeyboardEligibleV1(row)).toBe(row.eligible);
  const event = { key: "ArrowRight", ctrlKey: false, metaKey: false, shiftKey: false, altKey: false };
  const bindings = [{ keys: "arrowright", action: { action: "fixture.action" } }];
  const bound = editorBindsKeyV1(event, bindings, new Map());
  expect(bound).toBe(true);
  expect(worldKeyboardEligibleV1({ bound, prevented: false, composing: false })).toBe(false);
  expect(editorBindsKeyV1(event, [], new Map())).toBe(false);
});
