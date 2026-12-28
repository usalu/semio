import { expect, test } from "bun:test";
import { importLandingV1 } from "./🚦️import-landing/🟦️.ts";
import { importOutcomeV1 } from "./🛬️import-outcome/🟦️.ts";
import { fittedPictureSizeV1 } from "../../../🛠️ShellHelpers/📐️picture-limit/🟦️.ts";

test("import landing distinguishes missing, overtaken, and refused completion", () => {
  expect(importLandingV1(null, false, () => false).kind).toBe("unconfirmed");
  expect(importLandingV1({ fault: { fault: { code: "old" } } }, false, code => code === "old").kind).toBe("overtaken");
  expect(importLandingV1({ fault: { fault: { code: "bad" } } }, false, () => false).kind).toBe("refused");
});

test("import outcome waits for landing and compares document bytes", async () => {
  const archive = (value: number) => ({ parent_pack: Uint8Array.of(value), parent_spr: [], members: [] });
  expect(await importOutcomeV1([Promise.resolve(true)], archive(1), async () => archive(2))).toBe("changed");
  expect(await importOutcomeV1([Promise.resolve(true)], archive(1), async () => archive(1))).toBe("unchanged");
  expect(await importOutcomeV1([Promise.resolve(false)], archive(1), async () => archive(1))).toBe("reported");
});

test("picture fitting preserves a bounded extent", () => {
  expect(fittedPictureSizeV1(100, 50, 1250)).toEqual({ width: 50, height: 25 });
  expect(fittedPictureSizeV1(10, 5, 50)).toEqual({ width: 10, height: 5 });
});
