import { expect, test } from "bun:test";
import { importLandingV1 } from "./🟦️.ts";
import cases from "./🔣️.json";

for (const row of cases) test(row.name, () => {
  const landing = importLandingV1(row.completion, row.abandoned, (code) => code === "interactive-job.stale");
  expect(landing.kind as string).toBe(row.landing);
  if (landing.kind === "refused") expect(landing.fault.code).toBe(row.completion!.fault!.fault.code);
});
