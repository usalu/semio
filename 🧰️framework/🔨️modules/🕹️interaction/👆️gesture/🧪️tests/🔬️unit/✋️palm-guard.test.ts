import { expect, it } from "vitest";
import fixture from "../🧫️fixtures/✋️palm-guard.json" with { type: "json" };
import { PalmGuard } from "../../🟦️.ts";

it("rejects palms as the fixture says", () => {
  for (const row of fixture.cases) {
    const guard = new PalmGuard();
    for (const [phase, pointerType, pointerId, at, expected] of row.events) expect(guard.read(phase as "down", pointerType as string, pointerId as number, at as number), row.name).toBe(expected);
  }
});
