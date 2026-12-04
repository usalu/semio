import { expect, test } from "bun:test";
import fixture from "./🧫️activation.json";
import { playgroundActivationRequiredV1 } from "../🟦️.ts";

for (const row of fixture.cases) {
  test(row.id, () => {
    expect(playgroundActivationRequiredV1("selected", "prototype", fixture.required, row.receipt ?? undefined)).toBe(row.shouldActivate);
  });
}
