/** 🧪️ Oracle for `🧫️fixtures/▶️solve-window.json`: a run starts on the dispatching window, else the focused one. */
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/▶️solve-window.json";

test("the run window of a solve", () => {
  for (const row of fixture.cases as { windowId?: string; focusedWindowId?: string; expected: string | null }[]) expect(row.windowId ?? row.focusedWindowId ?? null, JSON.stringify(row)).toBe(row.expected);
});
