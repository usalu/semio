/** 📏️ The distance vectors against the platform's own `Intl.NumberFormat`. */
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/📏️distances.json";

test("the measured texts are Intl's numbers with the unit", () => {
  for (const { metres, factor, places, en, de } of fixture.cases) {
    const unit = en.split(" ")[1]!;
    for (const [locale, text] of [["en-US", en], ["de-DE", de]] as const) {
      expect(`${new Intl.NumberFormat(locale, { minimumFractionDigits: places, maximumFractionDigits: places, useGrouping: false }).format(metres / factor)} ${unit}`).toBe(text);
    }
  }
});
