import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/🏁️end-headline.json";
import { toolRunEndHeadline } from "../../🏷️actions-labels/🟦️.ts";

describe("headline of an ended tool run", () => {
  it.each(fixture.cases)("$case", ({ ending, resolved, locale, headline }: { ending?: { verdict: string; reason: string }; resolved?: { decided: number; total: number }; locale: string; headline: unknown }) => {
    expect(toolRunEndHeadline(ending, resolved, locale as "en" | "de") ?? null).toEqual(headline);
  });
});
