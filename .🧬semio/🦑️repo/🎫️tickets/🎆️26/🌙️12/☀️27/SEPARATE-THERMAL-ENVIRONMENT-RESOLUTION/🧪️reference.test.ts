import { expect, it } from "vitest";
import adapter from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🌤️reference-environment/🟦️.ts";

for (const name of ["validation", "precedence", "unknown-preset"] as const) {
  it(`matches the independent reference for ${name}`, async () => {
    const scenario = adapter.scenarios[name]!;
    const subject = await scenario.subject!({} as never);
    const oracle = await scenario.oracle!({} as never);
    expect(subject.projection).toEqual(oracle.projection);
  });
}
