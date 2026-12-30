import { expect, test } from "bun:test";
import i18next from "i18next";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { browserStoreTextV1, type BrowserStoreNoticeV1 } from "../🟦️.ts";

test("every browser storage notice matches i18next in English and German", async () => {
  const messages = schema.definitions.Messages.const;
  const oracle = i18next.createInstance();
  const resources = {
    en: { translation: Object.fromEntries(Object.entries(messages).map(([notice, text]) => [notice, text.en])) },
    de: { translation: Object.fromEntries(Object.entries(messages).map(([notice, text]) => [notice, text.de])) },
  };
  await oracle.init({ resources, fallbackLng: false, supportedLngs: ["en", "de"] });
  for (const notice of Object.keys(messages) as BrowserStoreNoticeV1[]) {
    expect(browserStoreTextV1("en", notice)).toBe(oracle.t(notice, { lng: "en" }));
    expect(browserStoreTextV1("de", notice)).toBe(oracle.t(notice, { lng: "de" }));
    expect(browserStoreTextV1("en", notice)).not.toBe(browserStoreTextV1("de", notice));
  }
});
