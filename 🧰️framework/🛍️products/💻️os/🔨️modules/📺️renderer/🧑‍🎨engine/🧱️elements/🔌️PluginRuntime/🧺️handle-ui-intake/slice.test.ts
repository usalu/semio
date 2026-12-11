import { expect, test } from "bun:test";
import { createUiIntakeSliceV1, PLUGIN_UI_INTAKE_SLICE_MS, PLUGIN_UI_INTAKE_YIELD_STRIDE, uiIntakeOwesYieldV1 } from "../🔁️turn-settle/🟦️.ts";

test("a drive owes the yield every stride of steps, exactly like the pure predicate, while the clock stands still", () => {
  const slice = createUiIntakeSliceV1(() => 0);
  const owed: number[] = [];
  for (let step = 1; step <= 4 * PLUGIN_UI_INTAKE_YIELD_STRIDE; step += 1) if (slice.owes(step)) owed.push(step);
  expect(owed).toEqual([1, 2, 3, 4].map(index => index * PLUGIN_UI_INTAKE_YIELD_STRIDE));
  for (let step = 0; step <= 4_096; step += 1) expect(createUiIntakeSliceV1(() => 0).owes(step)).toBe(uiIntakeOwesYieldV1(step));
});

test("a drive owes the yield once its slice of wall time is spent and restarts the slice at the first step after the yield", () => {
  let now = 0;
  const slice = createUiIntakeSliceV1(() => now);
  expect(slice.owes(1)).toBe(false);
  now = PLUGIN_UI_INTAKE_SLICE_MS - 1; expect(slice.owes(2)).toBe(false);
  now = PLUGIN_UI_INTAKE_SLICE_MS; expect(slice.owes(3)).toBe(true);
  now = 10 * PLUGIN_UI_INTAKE_SLICE_MS; expect(slice.owes(4)).toBe(false);
  now += PLUGIN_UI_INTAKE_SLICE_MS - 1; expect(slice.owes(5)).toBe(false);
  now += 1; expect(slice.owes(6)).toBe(true);
});
