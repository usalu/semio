import { describe, expect, it } from "vitest";
import { searchTree, treeIsWindowed, treeRowCount } from "../../🔎️search/🟦️.ts";
import type { TreeDataItem, TreeDataSection } from "../../📋️data/🟦️.ts";
import fixture from "./🔣️.json";

const sections = fixture.rows as unknown as TreeDataSection[];
const ids = (items: readonly TreeDataItem[]): string[] => items.flatMap((item) => [item.id, ...ids(item.items ?? [])]);

describe("tree search", () => {
  it.each(fixture.cases)("filters for '$query'", ({ query, ids: expected, open, hits }) => {
    const result = searchTree(sections, query);
    expect(result.sections.flatMap((section) => ids(section.items ?? []))).toEqual(expected);
    expect(result.openItemIds).toEqual(open);
    expect(result.hits).toBe(hits);
  });

  it("counts rows and knows a windowed tree", () => {
    expect(treeRowCount(sections)).toBe(4);
    expect(treeIsWindowed(sections)).toBe(false);
    expect(treeIsWindowed([{ ...sections[0]!, window: { total: 9, offset: 0 } as never }])).toBe(true);
  });
});
