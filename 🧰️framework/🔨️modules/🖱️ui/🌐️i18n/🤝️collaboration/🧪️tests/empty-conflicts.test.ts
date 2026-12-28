import { expect, test } from "bun:test";
import i18next from "i18next";
import { createUiI18nInstance } from "../../🔡️instance/🟦️.ts";
import { collaborationDe, collaborationEn } from "../🟦️.ts";
import cases from "./empty-conflicts.json";

test("the empty conflicts panel has a label in each language and terminology", async () => {
  for (const [language, ui] of Object.entries({ en: collaborationEn, de: collaborationDe })) {
    const owned = createUiI18nInstance({ language, supportedLanguages: Object.keys(cases.languages) });
    owned.addBundle(language, { ui });
    const oracle = i18next.createInstance();
    await oracle.init({ lng: language, fallbackLng: false, resources: { [language]: { translation: { ui } } } });
    for (const terminology of cases.terminologies) {
      const key = `${cases.key}.${terminology}`;
      expect(owned.t(key)).toBe(cases.languages[language as keyof typeof cases.languages]);
      expect(oracle.t(key)).toBe(owned.t(key) as string);
    }
  }
});
