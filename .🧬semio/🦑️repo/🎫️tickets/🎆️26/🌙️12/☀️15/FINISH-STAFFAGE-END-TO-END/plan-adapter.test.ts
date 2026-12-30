import { expect, it } from "vitest";
import adapter from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧍️plan-projection/🟦️.ts";

for (const [id, scenario] of Object.entries(adapter.scenarios)) {
  it(id, async () => {
    const subject = await scenario.subject();
    const oracle = await scenario.oracle();
    expect(subject.projection).toEqual(oracle.projection);
  });
}
