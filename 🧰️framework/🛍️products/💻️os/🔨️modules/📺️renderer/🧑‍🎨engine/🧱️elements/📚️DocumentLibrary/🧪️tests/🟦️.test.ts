import { expect, test } from "bun:test";
import i18next from "i18next";
import { documentLibraryTextV1 } from "../🟦️.tsx";
import cases from "./cases.json" with { type: "json" };

const oracle = i18next.createInstance();
await oracle.init({ fallbackLng: false, resources: {
  en: { translation: { noCheckIn: cases[0].expected } },
  de: { translation: { noCheckIn: cases[1].expected } },
} });

test.each(cases)("$locale", ({ locale, expected }) => {
  const values = locale === "fr" ? [oracle.getFixedT("en")("noCheckIn"), oracle.getFixedT("de")("noCheckIn")] : [oracle.getFixedT(locale)("noCheckIn")];
  const written = documentLibraryTextV1(locale, "noCheckIn");
  expect(written).toBe(expected);
  for (const value of values) expect(written).toContain(value);
});
