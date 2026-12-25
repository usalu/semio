/** 🔘️ The list corpus drawn by the TypeScript twin, each paragraph checked against lodash. */
import range from "lodash/range";
import zip from "lodash/zip";
import { describe, expect, it } from "vitest";
import corpus from "../🧫️fixtures/🔘️lists.json" with { type: "json" };
import { listedText } from "../../🟦️.ts";

describe("layout list corpus", () => {
  it("puts every listed paragraph behind its marker", () => {
    for (const row of corpus.cases) {
      const drawn = listedText(row.content, row.paragraphs);
      expect(drawn.replaceAll("\n", ""), row.name).toBe(row.text);
      const lines = row.content.split("\n");
      expect(lines.length, row.name).toBe(row.paragraphs.length);
      for (const [at, pair] of zip(range(lines.length), drawn.split("\n"))) expect(pair!.endsWith(lines[at!]!), row.name).toBe(true);
    }
  });
});
