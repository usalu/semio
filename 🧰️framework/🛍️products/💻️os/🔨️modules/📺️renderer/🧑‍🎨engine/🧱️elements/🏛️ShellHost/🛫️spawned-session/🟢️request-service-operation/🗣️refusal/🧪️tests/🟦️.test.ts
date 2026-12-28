import { expect, test } from "bun:test";
import { serviceRefusalTextV1 } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

test.each(fixture.cases)("$message", ({ message, told }) => {
  const [en, de] = ["en", "de-CH"].map((locale) => serviceRefusalTextV1(new Error(message), locale));
  expect([en !== null, de !== null, told && en !== de]).toEqual([told, told, told]);
});
