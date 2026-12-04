import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

test("the Results owner fixture follows source, focus and roster priority", () => {
  const rows = JSON.parse(readFileSync("✏️s/🔌️plugins/📕️norm/🪟️results/🎚️config/🧪️tests/🔬️unit/🎯️targets.json", "utf8"));
  for (const row of rows) {
    const results = new Map(row.windows.filter((window: string[]) => window[1] === "results").map((window: string[]) => [window[0], window[0]]));
    const actual = results.get(row.source) ?? results.get(row.focused) ?? results.keys().next().value ?? null;
    expect(actual).toBe(row.target);
  }
});
