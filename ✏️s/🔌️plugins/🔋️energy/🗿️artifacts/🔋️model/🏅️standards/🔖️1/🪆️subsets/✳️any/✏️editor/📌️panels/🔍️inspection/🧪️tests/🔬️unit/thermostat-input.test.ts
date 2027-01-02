import { expect, test } from "bun:test";
import Ajv from "ajv";
import Decimal from "decimal.js";
import fixture from "./thermostat-input.json";
import schema from "./thermostat-input.schema.json";

test("the neutral thermostat input cases are finite numerical values", () => {
  expect(new Ajv().compile(schema)(fixture)).toBe(true);
  for (const { input, valid } of fixture.values) {
    let finite = false;
    try { finite = new Decimal(input).isFinite(); } catch {}
    expect(finite).toBe(valid);
  }
});

test("the mounted thermostat bridge carries an explicit finite-value refusal", async () => {
  const source = await Bun.file(new URL("../../../../🎮️commands/🦀️.rs", import.meta.url)).text();
  const arm = source.slice(source.indexOf("super::SET_THERMOSTAT_SETPOINTS_ACTION_ID =>"), source.indexOf("super::SET_SITE_ACTION_ID =>"));
  expect(arm).toContain("THERMOSTAT_THROTTLE_CODE");
  expect(source).toContain(fixture.code);
  expect(arm).toContain("is_finite()");
  expect(source).toContain(fixture.en);
  expect(source).toContain(fixture.de);
});

test("the app registers the localized refusal for the existing notice surface", async () => {
  const notices = await Bun.file(new URL("../../../../📄️natural-file/🦀️.rs", import.meta.url)).text();
  expect(notices).toContain("(THERMOSTAT_THROTTLE_CODE, LocalizedLabel::native(THERMOSTAT_THROTTLE_EN, THERMOSTAT_THROTTLE_DE))");
});
