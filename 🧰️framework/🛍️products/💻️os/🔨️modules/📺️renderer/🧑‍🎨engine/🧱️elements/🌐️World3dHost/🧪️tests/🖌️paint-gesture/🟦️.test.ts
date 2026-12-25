import { expect, test } from "bun:test";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { WORLD_PAINT_IDLE, worldPaintStep, type WorldPaintEvent } from "../../🧮️gumball-math/🟦️.ts";

for (const { name, steps, idle } of fixture) {
  test(name, () => {
    let gesture = WORLD_PAINT_IDLE;
    for (const [index, [event, dispatched]] of steps.entries()) {
      const next = worldPaintStep(gesture, event as unknown as WorldPaintEvent);
      expect(next.dispatch, `step ${index}`).toEqual(dispatched as never);
      gesture = next.gesture;
    }
    expect(gesture).toEqual({ ...WORLD_PAINT_IDLE, clickConsumed: !idle });
  });
}
