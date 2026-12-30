/** 📱️ Which screens count as a phone, held either way. */
import { expect, test } from "bun:test";
import { guestMemoryDeviceClassV1 } from "../🟦️.ts";
import screens from "../🧫️fixtures/🖥️screens.json";

test("📱️ a phone held sideways stays a phone", () => {
  for (const { width, height, device } of screens) expect([width, height, guestMemoryDeviceClassV1(width ?? Number.NaN, height ?? Number.NaN)]).toEqual([width, height, device]);
});
