/** 🧫️ The text-edit corpus checked against jsdiff: what each input case expects is the typed change applied to the committed story. */
import { applyPatch, createPatch, diffChars } from "diff";
import { describe, expect, it } from "vitest";
import corpus from "./🧫️fixtures/🔣️.json" with { type: "json" };

const lines = (text: string): string => `${[...text].join("\n")}\n`;
const scalars = (patched: string): string => patched.split("\n").join("");

describe("layout text edit corpus", () => {
  it("expects the committed story with the last typed change applied", () => {
    for (const row of corpus.inputs) {
      const adopted = row.revision !== 0 || row.committed === row.base || row.committed === row.value;
      if (adopted) {
        expect(row.story, row.name).toBe(row.input);
        continue;
      }
      const ancestor = diffChars(row.committed, row.value).length <= diffChars(row.committed, row.base).length ? row.value : row.base;
      const patched = applyPatch(lines(row.committed), createPatch("story", lines(ancestor), lines(row.input), "", "", { context: 1 }), { fuzzFactor: 1 });
      expect(patched === false ? null : scalars(patched), row.name).toBe(row.story);
    }
  });
});
