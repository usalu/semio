import { expect, it } from "vitest";
import fixture from "../🧫️fixtures/🎡️wheel-intent.json" with { type: "json" };
import { canvasWheelIntentV1 } from "../../🧭️navigation/🟦️.ts";

it("reads a wheel event as a notch, a pan or a pinch", () => {
  for (const row of fixture.cases) {
    const actual = canvasWheelIntentV1({ deltaX: row.deltaX, deltaY: row.deltaY, deltaMode: 0, ctrlKey: row.command, metaKey: false, shiftKey: row.shift }, row.scrolling);
    expect(actual.kind, row.name).toBe(row.expected.kind);
    for (const [key, value] of Object.entries(row.expected)) if (key !== "kind") expect((actual as unknown as Record<string, number>)[key], row.name).toBeCloseTo(value as number, 5);
  }
});
