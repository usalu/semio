/** 🎯️ The lane layout retains every event and prevents intersecting targets. */
import { describe, expect, it } from "vitest";
import { eventLanes } from "../../🔨️modules/🔬️detail/🎞️clips/🟦️.tsx";

describe("timeline event lanes", () => {
  it.each([[320, 44], [760, 44], [1200, 24]])("keeps coincident and nearby events separate at %i px", (width, marker) => {
    const times = [0, 0.15, 0.15, 0.17, 0.4, 0.9, 1, 0.61];
    const lanes = eventLanes(times, 1, width, marker);
    expect(lanes).toHaveLength(times.length);
    for (let a = 0; a < times.length; a++) for (let b = a + 1; b < times.length; b++) {
      if (lanes[a] === lanes[b]) expect(Math.abs(times[a]! - times[b]!) * width).toBeGreaterThanOrEqual(marker);
    }
  });
  it("keeps clamped endpoint events separated and retains all identities", () => {
    const times = [-1, 0, 0, 1, 1, 2];
    const lanes = eventLanes(times, 1, 200, 44);
    expect(new Set(lanes.slice(0, 3)).size).toBe(3);
    expect(new Set(lanes.slice(3)).size).toBe(3);
    expect(eventLanes([], 1, 200, 44)).toEqual([]);
  });
  it("reflows safely when the track narrows or marker grows", () => {
    const times = [0.1, 0.2, 0.3];
    expect(new Set(eventLanes(times, 1, 1000, 44)).size).toBe(1);
    expect(new Set(eventLanes(times, 1, 200, 44)).size).toBeGreaterThan(1);
    expect(new Set(eventLanes(times, 1, 1000, 150)).size).toBeGreaterThan(1);
  });
});
