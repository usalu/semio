/** 🧪️ The shared nest vectors against the React accept rule; the DataTransfer type list is the third-party contract: a row drag keeps its reorder kind. */
import { describe, expect, test } from "bun:test";
import { resolveTreeDropPosition, TREE_ROW_NEST_MIME, treeForeignDropMime, treeRowAcceptsDrop, treeRowNests } from "../🧲️drag-drop/🟦️.tsx";
import fixture from "./🧫️fixtures/🧲️drag-drop/🔣️.json";

const reorder = "application/x-semio-tree-row-reorder";

describe("tree row nesting", () => {
  for (const row of fixture.nestRows)
    test(`${row.nests ? "nesting" : "plain"} row, ${row.position}`, () => {
      const dragData = { [reorder]: "{}", ...(row.nests ? { [TREE_ROW_NEST_MIME]: "" } : {}) };
      expect(treeRowAcceptsDrop(dragData, reorder, row.position as "before" | "after" | "inside")).toBe(row.accepts);
    });
  test("a drop anywhere on a row that takes no children reorders, and only a nesting row has a middle", () => {
    const at = (clientY: number, nests: boolean) => {
      const dragData = { [reorder]: "{}", ...(nests ? { [TREE_ROW_NEST_MIME]: "" } : {}) };
      const event = { clientY, currentTarget: { getBoundingClientRect: () => ({ top: 0, height: 24 }) } } as unknown as Parameters<typeof resolveTreeDropPosition>[0];
      const position = resolveTreeDropPosition(event, treeRowNests(dragData, reorder));
      expect(treeRowAcceptsDrop(dragData, reorder, position)).toBe(true);
      return position;
    };
    expect([1, 11, 13, 23].map((y) => at(y, false))).toEqual(["before", "before", "after", "after"]);
    expect([1, 12, 23].map((y) => at(y, true))).toEqual(["before", "inside", "after"]);
  });
  test("dragging a nesting row stays a row reorder", () => {
    expect(treeForeignDropMime([TREE_ROW_NEST_MIME, reorder], reorder)).toBeUndefined();
  });
});
