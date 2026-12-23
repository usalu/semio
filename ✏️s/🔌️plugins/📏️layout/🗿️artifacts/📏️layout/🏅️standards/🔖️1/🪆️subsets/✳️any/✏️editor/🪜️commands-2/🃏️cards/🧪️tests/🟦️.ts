import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔣️edits.json";

/** 🔬️ Every expected content is the canonical spelling an independent JSON writer produces. */
describe("card field edit vectors", () => {
  test("expected contents are canonical JSON", () => {
    for (const row of fixture.edits) {
      if (!row.expected) continue;
      const record = JSON.parse(row.expected) as Record<string, unknown>;
      expect(JSON.stringify(Object.fromEntries(Object.entries(record).sort(([a], [b]) => (a < b ? -1 : 1))))).toBe(row.expected);
    }
  });
  test("dropped files match one media type or extension", () => {
    for (const drop of fixture.drops) {
      const extension = drop.name.split(".").pop()!.toLowerCase();
      const row = fixture.media.find((media) => media.mime === drop.mime) ?? fixture.media.find((media) => media.extensions.includes(extension));
      expect(row?.kind ?? null).toBe(drop.kind);
    }
  });
});
