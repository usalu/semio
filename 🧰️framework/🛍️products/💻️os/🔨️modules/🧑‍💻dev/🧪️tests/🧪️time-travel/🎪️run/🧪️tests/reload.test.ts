import { expect, test } from "bun:test";

test("the runner loads and consumes only its page reload once", async () => {
  const runner = await import("../🟦️.ts");
  expect(typeof runner.runProbe).toBe("function");
  const state = await import("../../../../../../../../🔨️modules/⏪️time-travel/🧪️testing/🧠️state/🟦️.ts");
  const main = {} as Parameters<typeof state.setPage>[0];
  const other = {} as Parameters<typeof state.setPage>[0];
  state.setPage(main);
  state.setProbeReloadAt(1000);
  expect(state.consumeProbeReloadForPageV1(other, 1001)).toBe(false);
  expect(state.consumeProbeReloadForPageV1(main, 1001)).toBe(true);
  expect(state.consumeProbeReloadForPageV1(main, 1002)).toBe(false);
  state.setProbeReloadAt(1000);
  expect(state.consumeProbeReloadForPageV1(main, 9000)).toBe(false);
});
