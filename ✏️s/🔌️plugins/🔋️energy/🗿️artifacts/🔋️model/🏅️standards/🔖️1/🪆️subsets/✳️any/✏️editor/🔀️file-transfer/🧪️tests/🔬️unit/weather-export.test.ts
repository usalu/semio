import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./weather-export.json";

describe("weather export fixture", () => {
  test("has a valid independent JSON schema and enumerates all cases", () => {
    const validate = new Ajv({ allErrors: true }).compile({
      type: "object",
      required: ["formats", "sources", "messages"],
      additionalProperties: false,
      properties: {
        formats: { type: "array", uniqueItems: true, minItems: 3, maxItems: 3, items: { enum: ["json", "txt", "zip"] } },
        sources: { type: "array", minItems: 6, maxItems: 6, items: { type: "object", required: ["id", "warn"], additionalProperties: false, properties: { id: { enum: ["none", "denver", "synthetic", "heating", "cooling", "linked"] }, warn: { type: "boolean" } } } },
        messages: { type: "object", required: ["en", "de"], additionalProperties: false, properties: { en: { type: "string", minLength: 1 }, de: { type: "string", minLength: 1 } } }
      }
    });
    expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
    expect(new Set(fixture.sources.map(({ id }) => id)).size).toBe(6);
    expect(fixture.sources.map(({ id, warn }) => [id, warn])).toEqual(fixture.sources.map(({ id }) => [id, id === "linked"]));
    expect(fixture.messages.en).toContain("link to the weather file");
    expect(fixture.messages.en).toContain("Select the file again");
    expect(fixture.messages.de).toContain("Verknüpfung zur Wetterdatei");
    expect(fixture.messages.de).toContain("Wählen Sie die Datei erneut aus");
  });
});
