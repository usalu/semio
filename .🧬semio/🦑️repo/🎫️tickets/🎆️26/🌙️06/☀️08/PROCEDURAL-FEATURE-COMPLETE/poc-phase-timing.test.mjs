import { test, expect } from "bun:test";
import { extent } from "d3-array";
import fixture from "./poc-phase-timing.json" with { type: "json" };
import { createPhaseTimingsV1 } from "./poc-phase-timing.mjs";

test("monotonic loopback checkpoints retain exact complete and partial durations", () => {
  let now = fixture.origin;
  const timings = createPhaseTimingsV1(() => now, fixture.origin);
  for (const [name, time] of fixture.points) {
    now = time;
    timings.mark(name);
    if (name === "graphRestored") {
      const partial = timings.snapshot();
      expect(partial.scope).toBe(fixture.scope);
      expect(partial.durations.reloadToGraphMs).toBe(fixture.durations.reloadToGraphMs);
      expect(partial.durations.reloadToRepaintMs).toBeUndefined();
      expect(partial.checkpoints.reloadPaint).toBeUndefined();
    }
  }
  const actual = timings.snapshot();
  expect(actual.scope).toBe(fixture.scope);
  expect(actual.durations).toEqual(fixture.durations);
  const pairs = { inputDeliveryMs: ["interactionStart","lastInputDelivered"], deliveryToTargetMs: ["lastInputDelivered","targetObserved"], targetToPaintMs: ["targetObserved","editedPaint"], interactionToPaintMs: ["interactionStart","editedPaint"], reloadNavigationMs: ["reloadStart","reloadNavigation"], reloadToGraphMs: ["reloadStart","graphRestored"], graphToRepaintMs: ["graphRestored","reloadPaint"], reloadToRepaintMs: ["reloadStart","reloadPaint"] };
  for (const [name, [from, to]] of Object.entries(pairs)) {
    const [low, high] = extent([actual.checkpoints[from], actual.checkpoints[to]]);
    expect(actual.durations[name]).toBe(high - low);
  }
  now = 2000; timings.mark("interactionStart");
  expect(timings.snapshot().checkpoints.interactionStart).toBe(10);
});
