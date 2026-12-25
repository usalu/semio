/** #️⃣ The page field corpus resolved by the TypeScript twin, its digits and byte places checked with lodash. */
import range from "lodash/range";
import sortedUniq from "lodash/sortedUniq";
import { describe, expect, it } from "vitest";
import corpus from "../🧫️fixtures/#️⃣page-fields.json" with { type: "json" };
import { PAGE_COUNT, PAGE_NUMBER, resolvePageFields } from "../../🟦️.ts";

describe("layout page field corpus", () => {
  it("resolves every marker and maps each drawn character back to its story bytes", () => {
    const bytes = (text: string) => new TextEncoder().encode(text).length;
    for (const row of corpus.cases) {
      const resolved = resolvePageFields(row.content, row.page, row.pages);
      expect(resolved.text, row.name).toBe(row.content.replaceAll(PAGE_NUMBER, String(row.page + 1)).replaceAll(PAGE_COUNT, String(row.pages)));
      expect(resolved.text, row.name).toBe(row.text);
      const characters = [...resolved.text], starts = characters.map((_, at) => bytes(characters.slice(0, at).join("")));
      expect(characters.map((character, at) => [resolved.story(starts[at]!, false), resolved.story(starts[at]! + bytes(character), true)]), row.name).toEqual(row.ranges);
      const boundaries = sortedUniq(row.ranges.map((pair) => pair[0]));
      expect(boundaries, row.name).toEqual(range(0, row.content.length).map((at) => bytes(row.content.slice(0, at))));
    }
  });
});
