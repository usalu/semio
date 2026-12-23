/** 🚧️ Oracle of the wgpu host's instance refusal fixture: ICU writes the numbers and CLDR plural rules tell them apart, and the capacity is read from the Rust registry. */
import { describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import fixture from "../../../../♾️infinite/🌍️world/🎛️host/🧪️tests/🧫️fixtures/🚧️instance-refusal.json";

const registry = readFileSync(resolve(import.meta.dirname, "../../../../♾️infinite/🌍️world/🗃️model/🔖️interaction-transaction/🦀️.rs"), "utf8");
const templates = {
  en: (instances: string, capacity: string) => [`Too many objects to draw: ${instances} (limit ${capacity}).`, "This view is not up to date."],
  de: (instances: string, capacity: string) => [`Zu viele Objekte zum Zeichnen: ${instances} (höchstens ${capacity}).`, "Diese Ansicht ist nicht aktuell."],
};

describe("instance refusal", () => {
  it("uses the registry's capacity", () => {
    expect(Number(/WORLD_INTERACTION_OBJECT_CAPACITY: usize = (\d+);/.exec(registry)?.[1])).toBe(fixture.capacity);
  });

  it("speaks only above the capacity, with ICU numbers, in English and German", () => {
    for (const row of fixture.cases)
      for (const locale of ["en", "de"] as const) {
        const format = new Intl.NumberFormat(locale, { useGrouping: false });
        const expected = row.instances > fixture.capacity ? templates[locale](format.format(row.instances), format.format(fixture.capacity)) : null;
        expect(row[locale]).toEqual(expected);
      }
  });
});
