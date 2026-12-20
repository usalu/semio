/** 🧪️ Acceptance must fail if navigation invalidates the run, even after passing verdicts. */
import Ajv from "ajv";
import type { Page } from "playwright";
import { expect, it } from "vitest";
import { consumeProbeReloadForPageV1, setPage, setProbeReloadAt } from "../../../../../../../../🔨️modules/⏪️time-travel/🧪️testing/🧠️state/🟦️.ts";
import { timeTravelAcceptanceStatusV1 } from "../🟦️.ts";
import { timeTravelStepPlanV1 } from "../../🧭️steps/🟦️.ts";
import cases from "./🔣️.json";
import reloads from "./🔃️reloads.json";
import stepPlans from "./🧭️steps.json";

const accepts = new Ajv({ strict: true }).compile({
  type: "object",
  required: ["verdicts", "failed", "uncaught", "hard", "cancelled", "invalidatedBy"],
  properties: {
    verdicts: { type: "integer", minimum: 1 },
    failed: { const: 0 },
    uncaught: { const: 0 },
    hard: { const: 0 },
    cancelled: { const: false },
    invalidatedBy: { type: "null" },
  },
});

it.each(cases)("$name", ({ run, expected }) => {
  expect(accepts(run)).toBe(expected === "pass");
  expect(timeTravelAcceptanceStatusV1(run)).toBe(expected);
});

it.each(reloads)("$name", ({ events }) => {
  const pages = { author: {} as Page, reader: {} as Page };
  setPage(pages.author);
  setProbeReloadAt(10_000);
  try {
    for (const { page, at, expected } of events) {
      expect(consumeProbeReloadForPageV1(pages[page as keyof typeof pages], at)).toBe(expected);
    }
  } finally {
    setProbeReloadAt(0);
  }
});

it.each(stepPlans)("$name", ({ order, expected }) => {
  const plan = timeTravelStepPlanV1(order);
  expect(plan).toEqual(expected);
  expect(new Set(plan.map(({ number }) => number)).size).toBe(plan.length);
});
