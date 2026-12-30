/** 🧭️ Runs the existing stale-chunk subject and Chromium oracle through the native test fallback. */
import { expect, test } from "vitest";
import adapter from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🧪️tests/🛟️stale-chunk/🟦️.ts";

for (const [name, { subject, oracle }] of Object.entries(adapter.scenarios)) {
  test(name, async () => {
    const expected = await subject!(undefined as never);
    const observed = await oracle!(undefined as never);
    expect(observed.projection).toEqual(expected.projection);
  }, 45_000);
}
