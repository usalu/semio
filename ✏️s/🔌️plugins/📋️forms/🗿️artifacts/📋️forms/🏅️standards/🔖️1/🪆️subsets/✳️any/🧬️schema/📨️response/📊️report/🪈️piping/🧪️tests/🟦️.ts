import { describe, expect, test } from "bun:test";
import fixture from "./🧫️fixtures/🔣️.json";
import { piped, placeholders, preview, type PipeAnchor } from "../🟦️.ts";

const values = fixture.values as Record<string, unknown>;

describe("forms answer piping", () => {
  test("shared cases", () => {
    for (const item of fixture.cases) {
      expect(piped(fixture.definition, item.anchor as PipeAnchor, item.template, values, fixture.words)).toBe(item.expected);
      expect(placeholders(item.template)).toEqual(item.placeholders);
    }
    for (const item of fixture.previews) expect(preview(fixture.definition, item.template)).toBe(item.expected);
  });

  test("placeholders agree with the platform RegExp", () => {
    const alphabet = ["{", "{", "}", "}", "a", " ", "ö", "\n"];
    let seed = 7;
    const random = () => (seed = (seed * 48271) % 2147483647);
    for (let round = 0; round < 2000; round++) {
      const template = Array.from({ length: random() % 16 }, () => alphabet[random() % alphabet.length]).join("");
      expect(placeholders(template)).toEqual(Array.from(template.matchAll(/\{\{([^{}]*)\}\}/g), match => match[1]!.trim()));
    }
  });

  test("a long answer is clipped by scalar values", () => {
    const long = fixture.clipped.character.repeat(fixture.clipped.length);
    expect(Array.from(piped(fixture.definition, "end", "{{name}}", { name: long }, fixture.words)).length).toBe(fixture.clipped.expectedLength);
  });
});
