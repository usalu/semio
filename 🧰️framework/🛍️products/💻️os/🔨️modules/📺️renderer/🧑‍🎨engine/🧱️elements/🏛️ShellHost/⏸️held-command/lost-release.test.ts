/** ⌛️ Verifies that an inactive retained press cannot strand a Draw preview. */
import { expect, test, vi } from "vitest";
import { createShellKeyboardV1, type HeldStepV1 } from "./🟦️.ts";
import { inputBarrierForRootV1 } from "../../🚦️input-order/🟦️.ts";
import fixture from "./lost-release.json";

test("a missing release closes one retained Draw nudge after its last repeat", async () => {
  vi.useFakeTimers();
  const owner = { shell: {}, pluginId: "draw", appId: "editor", instanceId: 1, windowId: "canvas" };
  const keyboard = createShellKeyboardV1(inputBarrierForRootV1(owner.shell));
  const other = createShellKeyboardV1(inputBarrierForRootV1({}));
  const seen: HeldStepV1[] = [];
  let resume!: () => void;
  const pending = new Promise<void>(resolve => { resume = resolve; });
  try {
    const run = async (step: HeldStepV1) => {
      seen.push(step);
      if (seen.length === 1) await pending;
    };
    keyboard.held.press("ArrowRight", "nudge", run, owner);
    await vi.advanceTimersByTimeAsync(fixture.repeatAfterMs);
    keyboard.held.press("ArrowRight", "nudge", run, owner);
    await vi.advanceTimersByTimeAsync(fixture.quietBeforeMs);
    expect(keyboard.held.open()).toBe(true);
    expect(seen).toEqual([fixture.held]);
    await vi.advanceTimersByTimeAsync(fixture.remainingMs);
    expect(keyboard.held.open()).toBe(false);
    expect(seen).toEqual([fixture.held]);
    await other.enqueue(async () => {});
    const settled = keyboard.held.finishFor("draw", 1);
    resume();
    await settled;
    keyboard.held.release("ArrowRight");
    await keyboard.enqueue(async () => {});
    expect(seen).toEqual(fixture.after);
  } finally {
    resume();
    keyboard.held.cancel();
    vi.useRealTimers();
  }
});

test("an explicitly closed window cannot leave a release deadline for the next window", async () => {
  vi.useFakeTimers();
  const origin = { shell: {}, pluginId: "draw", appId: "editor", instanceId: 1, windowId: "first" };
  const keyboard = createShellKeyboardV1(inputBarrierForRootV1(origin.shell));
  const seen: string[] = [];
  const record = (window: string) => async (step: HeldStepV1) => { seen.push(window + ":" + step.hold); };
  try {
    keyboard.held.press("ArrowRight", "nudge", record("first"), origin);
    await vi.advanceTimersByTimeAsync(fixture.repeatAfterMs);
    keyboard.held.cancel();
    keyboard.held.press("ArrowRight", "nudge", record("second"), { ...origin, windowId: "second" });
    await vi.advanceTimersByTimeAsync(fixture.quietBeforeMs + fixture.remainingMs - fixture.repeatAfterMs);
    expect(keyboard.held.open()).toBe(true);
    expect(seen).toEqual(["first:step", "first:cancel", "second:step"]);
    keyboard.held.release("ArrowRight");
    await keyboard.held.finishFor("draw", 1);
    await vi.runOnlyPendingTimersAsync();
    expect(seen).toEqual(["first:step", "first:cancel", "second:step", "second:commit"]);
  } finally {
    keyboard.held.cancel();
    vi.useRealTimers();
  }
});
