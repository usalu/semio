import { expect, test } from "bun:test";
import { iconIdToRustVariant } from "../../🔣️icons/🏗️builder/📽️projection/🟦️.ts";

test("metabolism stems map to Rust variants", () => {
  expect(iconIdToRustVariant("capsule_J")).toBe("CapsuleJ");
  expect(iconIdToRustVariant("cylindric-tambour_first-storey")).toBe("CylindricTambourFirstStorey");
});
