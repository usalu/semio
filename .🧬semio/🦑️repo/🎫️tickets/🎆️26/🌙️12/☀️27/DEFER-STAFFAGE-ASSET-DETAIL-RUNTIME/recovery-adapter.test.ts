/** 🧪️ Runs the authored recovery adapter and its Chromium oracle when the repo test runner cannot pin its kernel. */
import { expect, it } from "vitest";
import adapter from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🧪️tests/🛟️stale-chunk/🟦️.ts";

for (const [name, { subject, oracle }] of Object.entries(adapter.scenarios)) {
  if (!subject || !oracle) continue;
  it(name, async () => {
    const unusedContext = {} as Parameters<typeof subject>[0];
    const actual = await subject(unusedContext);
    const expected = await oracle(unusedContext);
    expect(actual.projection).toEqual(expected.projection);
  }, 30_000);
}
