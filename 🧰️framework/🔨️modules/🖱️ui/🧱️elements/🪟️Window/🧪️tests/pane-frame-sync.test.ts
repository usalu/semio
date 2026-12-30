/** 🪟️ Repeated pane changes share one measurement until the next frame. */
import { expect, it, vi } from "vitest";
import fixture from "./🧫️fixtures/pane-frame-sync.json";
import { paneFrameSyncV1 } from "../⏱️pane-sync/🟦️.ts";
it("measures immediately, coalesces updates, and cancels on disposal", () => {
  let queued: FrameRequestCallback | undefined;
  const request = vi.fn((callback: FrameRequestCallback) => { queued = callback; return 7; });
  const cancel = vi.fn();
  const measure = vi.fn();
  const sync = paneFrameSyncV1(measure, request, cancel);
  for (let i = 0; i < fixture.notifications; i++) sync.schedule();
  expect(measure).toHaveBeenCalledTimes(fixture.measurementsBeforeFrame);
  expect(request).toHaveBeenCalledTimes(1);
  queued!(0);
  expect(measure).toHaveBeenCalledTimes(fixture.measurementsAfterFrame);
  sync.schedule(); sync.dispose();
  expect(cancel).toHaveBeenCalledWith(7);
  queued!(1);
  expect(measure).toHaveBeenCalledTimes(fixture.measurementsAfterFrame);
});
