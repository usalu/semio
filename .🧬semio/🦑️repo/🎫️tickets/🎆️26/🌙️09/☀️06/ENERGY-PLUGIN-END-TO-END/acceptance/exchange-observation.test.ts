import {test, expect} from "bun:test";
import {observedExchange} from "./exchange-observation.ts";
import fixture from "./exchange-observation.fixture.json";
test("reopen observation rejects the still-active intervening document", () => {
  const original = fixture.original.window, other = fixture.intervening.window;
  expect(observedExchange("South Wall | " + other, original, other)).toBe(false);
  expect(observedExchange("South Wall | " + original, original, other)).toBe(true);
  expect(observedExchange(original + " | " + other, original, other)).toBe(false);
  expect(observedExchange("South Wall", original, other)).toBe(false);
  expect(observedExchange(original, original, original)).toBe(false);
});
