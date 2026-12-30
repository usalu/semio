import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./packed-journey-verdicts.json" with { type: "json" };
import { completePackedJourney } from "./packed-journey-verdicts.ts";

test("each locale and required step has a passing verdict and cancellation fails", () => {
  const schema = { type: "object", required: ["locales", "steps", "cases"], properties: { locales: { type: "array", items: { enum: ["en", "de"] }, minItems: 2 }, steps: { type: "array", items: { type: "integer" }, minItems: 1 }, cases: { type: "array", items: { type: "object", required: ["name", "aborted", "rows", "accepted"], properties: { name: { type: "string" }, aborted: { type: "boolean" }, rows: { type: "array", items: { type: "array", minItems: 3, maxItems: 3, items: [{ enum: ["en", "de"] }, { type: "integer" }, { type: "boolean" }] } }, accepted: { type: "boolean" } } } } } };
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  for (const row of fixture.cases) {
    const verdicts = row.rows.map(([locale, step, ok]) => ({ locale: String(locale), step: Number(step), ok: Boolean(ok) }));
    const oracle = !row.aborted && verdicts.every(item => item.ok) && fixture.locales.every(locale => fixture.steps.every(step => verdicts.some(item => item.locale === locale && item.step === step && item.ok)));
    expect(oracle).toBe(row.accepted);
    expect(completePackedJourney(row.aborted, verdicts, fixture.locales, fixture.steps)).toBe(row.accepted);
  }
});
