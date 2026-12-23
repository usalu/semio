/** 🧪️ Extension translations and problem rows against a shared catalogue, the catalogue checked against its JSON schema shape by Ajv. */

import Ajv from "ajv";
import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/🔣️.json";
import { catalogueProblems, localizeCatalogueSections, presentedTranslationParts } from "../🟦️.ts";

const text = { type: "object", required: ["en", "de"], properties: { en: { type: "string" }, de: { type: "string" } }, additionalProperties: false };

describe("flow extension texts", () => {
  it("uses catalogue texts that carry both languages", () => {
    const check = new Ajv().compile(text);
    for (const diagnostic of fixture.catalogue.diagnostics) expect(check(diagnostic.message)).toBe(true);
  });

  it("hands a canvas the extensions' translations as one object part", () => {
    const own = Object.assign({}, ...fixture.catalogue.extensions.map((extension) => extension.translations));
    expect(presentedTranslationParts(fixture.catalogue as never).map((part) => JSON.parse(part))).toEqual([own]);
    expect(presentedTranslationParts(undefined)).toEqual([]);
  });

  it.each(Object.entries(fixture.expected))("speaks %s", (language, expected) => {
    const [section, outputs] = localizeCatalogueSections(fixture.sections, fixture.catalogue, language);
    expect([outputs!.title, ...outputs!.items!.flatMap((item) => [item.name, item.summary])]).toEqual(expected.builtin);
    expect([section!.items![0]!.name, section!.items![0]!.summary]).toEqual([expected.name, expected.summary]);
    expect(catalogueProblems(fixture.sections, fixture.catalogue, language)).toEqual([expected.problem]);
  });
});
