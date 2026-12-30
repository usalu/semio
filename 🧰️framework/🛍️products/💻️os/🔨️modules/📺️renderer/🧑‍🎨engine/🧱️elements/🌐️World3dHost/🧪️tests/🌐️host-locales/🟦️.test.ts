/** 🌐️ Every host text reads the reader's language, and both without one; `Intl.Locale` says which language a tag names. */
import { expect, test } from "bun:test";
import { rigLabels } from "../../🎞️rig/🌐️labels/🟦️.ts";
import { rigProblemMessage } from "../../🎞️rig/🧬️lane/🟦️.ts";
import { worldRigRestPoseNoticeV1 } from "../../🎞️rig/📍️rest-pose/🟦️.ts";
import { worldCanvasMessage } from "../../🌤️view-environment/🟦️.ts";
import { world3dModellingStrings } from "../../📏️modelling/🟦️.tsx";
import { world3dArmedNavigationHint } from "../../📐️working-plane/🟦️.ts";
import fixture from "../../🧫️fixtures/🌐️host-locales.json";

const texts: Readonly<Record<string, (locale: string) => string>> = {
  "rig labels": (locale) => rigLabels(locale).stop,
  "rig fault": (locale) => rigProblemMessage("skin", locale),
  "rest pose": (locale) => worldRigRestPoseNoticeV1("{}", locale) ?? "",
  "canvas fault": (locale) => worldCanvasMessage("lost", locale),
  "navigation hint": (locale) => world3dArmedNavigationHint(locale),
  modelling: (locale) => world3dModellingStrings(locale).noData,
};

for (const { locale, reads } of fixture.locales) test(`${locale || "no locale"} reads ${reads.join(" and ")}`, () => {
  if (locale) expect(reads.length === 1).toBe(["en", "de"].includes(new Intl.Locale(locale.replace("_", "-")).language));
  for (const [name, text] of Object.entries(texts)) {
    const both = { en: text("en"), de: text("de") };
    expect(both.en, name).not.toBe(both.de);
    const actual = text(locale);
    for (const language of ["en", "de"] as const) expect(actual.includes(both[language].split(" Die ")[0]!.slice(0, 24)), `${name}: ${actual}`).toBe(reads.includes(language));
  }
});
