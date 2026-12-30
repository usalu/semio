import { describe, expect, it } from "vitest";
import { resolveUtilityActivationV1 } from "../🟦️.ts";
import fixture from "./utility-activation.json";

describe("window utility activation", () => {
  for (const { prior, request, select, next } of fixture.cases) {
    it(`resolves ${JSON.stringify({ prior, request, select })}`, () => {
      expect(resolveUtilityActivationV1(prior, request, select)).toBe(next);
    });
  }
});
