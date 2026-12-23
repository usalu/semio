import { describe, expect, test } from "vitest";
import fixture from "./🧫️fixtures/🔣️.json";
import { engagementKeyCommand, engagementNumber, engagementShortcutControlId, filterEngagementOptions, type EngagementKeySurface } from "../🟦️.ts";

describe("engagement keys", () => {
  test.each(fixture.numbers)("number $text", ({ text, value }) => expect(engagementNumber(text)).toBe(value));
  test.each(fixture.ranking)("$name", ({ typed, first }) => expect(filterEngagementOptions(typed, fixture.rankingOptions)[0]?.id ?? null).toBe(first));
  test.each(fixture.keys)("$name", (row) => {
    const command = engagementKeyCommand(
      { sessionActive: row.sessionActive ?? true, draft: row.draft ?? "", options: row.options ?? fixture.keyOptions, surface: row.surface as EngagementKeySurface, overrides: row.overrides as Record<string, string> | undefined },
      row,
    );
    expect(command).toEqual(row.command);
  });
  test("every option has a valid keybinding control id", () => {
    for (const option of fixture.keyOptions) expect(engagementShortcutControlId(option.id)).toMatch(/^[a-z][a-zA-Z0-9]*(\.[a-z][a-zA-Z0-9]*)*$/);
  });
});
