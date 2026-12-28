import { describe, expect, it } from "bun:test";
import { contributionFailureNoticeV1 } from "./notice.ts";
import i18next from "i18next";
import Ajv from "ajv";
import schema from "./notice-cases.schema.json";
import type { ContributionsPublishOutcome } from "./🟦️.ts";
import cases from "./notice-cases.json";

function fixtureLocale(value: string) {
  if (value !== "en" && value !== "de") throw new Error("Invalid fixture locale");
  return value;
}

describe("contribution failure notices", () => {
  for (const row of cases) it(row.id, () => {
    expect(contributionFailureNoticeV1(row.outcome as ContributionsPublishOutcome, row.current, fixtureLocale(row.locale), row.fault)).toEqual(row.expected);
  });
});

it("matches independent i18next interpolation and the neutral schema", async () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  const i18n = i18next.createInstance();
  await i18n.init({ lng: "en", interpolation: { escapeValue: false }, resources: { en: { translation: { generic: "Contributions could not be installed: {{reason}}" } }, de: { translation: { generic: "Beiträge konnten nicht installiert werden: {{reason}}", fault: "Beiträge konnten nicht installiert werden ({{code}}): {{message}}" } } } });
  for (const row of cases.filter(row => row.current && row.outcome.status === "failed")) {
    const text = i18n.t(row.fault ? "fault" : "generic", { lng: row.locale, reason: row.outcome.reason, ...row.fault });
    expect(contributionFailureNoticeV1(row.outcome as ContributionsPublishOutcome, row.current, fixtureLocale(row.locale), row.fault)?.text).toBe(text);
  }
});
