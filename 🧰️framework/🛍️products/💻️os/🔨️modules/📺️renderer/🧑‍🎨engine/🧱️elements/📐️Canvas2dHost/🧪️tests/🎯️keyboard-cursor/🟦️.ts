import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/🎯️keyboard-cursor/🔣️.json" with { type: "json" };
import { canvasKeyboardCursorModeV1, canvasKeyboardCursorStepV1, type CanvasKeyboardCursorCallV1, type CanvasKeyboardCursorV1 } from "../../🎯️keyboard-cursor/🟦️.tsx";

const size = fixture.size as unknown as readonly [number, number];

describe("canvas keyboard cursor", () => {
  it.each(fixture.cases)("$name", ({ mode, drafting, keys, cursor, calls, finish }) => {
    const declared = canvasKeyboardCursorModeV1(JSON.stringify([{ role: "meta", utility: "pen", gesture: drafting, keyboardCursor: { mode, finish: "canvasCommitDraft" } }]))!;
    let held: CanvasKeyboardCursorV1 | null = null;
    let finished: string | null = null;
    const made: CanvasKeyboardCursorCallV1[] = [];
    for (const key of keys) {
      const step = canvasKeyboardCursorStepV1(declared, held, key.replace("Shift+", ""), key.startsWith("Shift+"), size)!;
      held = step.cursor;
      finished = step.finish;
      made.push(...step.calls);
    }
    expect({ cursor: held, calls: made, finish: finished }).toEqual({ cursor, calls, finish });
  });

  it("leaves other keys to the app while hidden", () => {
    for (const key of fixture.ignored) expect(canvasKeyboardCursorStepV1({ mode: "click", finish: null, drafting: false, utility: "pen" }, null, key, false, size), key).toBeNull();
    expect(canvasKeyboardCursorModeV1('[{"role":"meta","utility":"selectDirect"}]')).toBeNull();
  });
});
