/** 🗣️ Independent bilingual witness for the room-name fixture. */
import { expect, test } from "bun:test";
import i18next from "i18next";
import fixture from "./🔣️.json" with { type: "json" };

test("the authored room label and area agree with the bilingual witness", async () => {
  const [office] = fixture.roomNames;
  const i18n = i18next.createInstance();
  await i18n.init({ lng: "en", fallbackLng: false, resources: { en: { translation: { room: "Open office · {{area}} m²" } }, de: { translation: { room: "Großraumbüro · {{area}} m²" } } } });
  for (const locale of ["en", "de"] as const) {
    expect(i18n.getFixedT(locale)("room", { area: 200 })).toBe(`${office![locale]} · 200 m²`);
  }
});
