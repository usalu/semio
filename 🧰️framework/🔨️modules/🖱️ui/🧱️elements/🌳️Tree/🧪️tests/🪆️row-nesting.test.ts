/** 🧪️ The shared nest vectors against the React accept rule; the DataTransfer type list is the third-party contract: a row drag keeps its reorder kind. */
import { describe, expect, test } from "bun:test";
import { TREE_ROW_NEST_MIME, treeForeignDropMime, treeRowAcceptsDrop } from "../🧲️drag-drop/🟦️.tsx";
import fixture from "./🧫️fixtures/🧲️drag-drop/🔣️.json";

const reorder = "application/x-semio-tree-row-reorder";

describe("tree row nesting", () => {
  for (const row of fixture.nestRows)
    test(`${row.nests ? "nesting" : "plain"} row, ${row.position}`, () => {
      const dragData = { [reorder]: "{}", ...(row.nests ? { [TREE_ROW_NEST_MIME]: "" } : {}) };
      expect(treeRowAcceptsDrop(dragData, reorder, row.position as "before" | "after" | "inside")).toBe(row.accepts);
    });
  test("dragging a nesting row stays a row reorder", () => {
    expect(treeForeignDropMime([TREE_ROW_NEST_MIME, reorder], reorder)).toBeUndefined();
  });
});
