import { expect, test } from "bun:test";

test("the driver stages module graph loads and exports the variant component reader", async () => {
  const stages = await import("../🟦️.ts");
  const held = await import("../📸️plan/✅️held/🟦️.ts");
  expect(typeof held.requirePreparedVariantPluginsV1).toBe("function");
  expect(typeof stages.componentDriverStagesV1).toBe("function");
});
