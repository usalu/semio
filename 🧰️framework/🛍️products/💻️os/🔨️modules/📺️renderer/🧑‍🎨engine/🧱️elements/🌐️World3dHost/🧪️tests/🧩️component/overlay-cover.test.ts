import { describe, expect, test } from "bun:test";
import { leftoverWorldOverlayCoveringSelectionV1, mergeWorldSelectionWithLeftoverV1, type LeftoverWorldSelectionOverlayV1 } from "../../🔗️instance-selection/🟦️.ts";

const cleared: LeftoverWorldSelectionOverlayV1 = { ids: [], hoveredId: null, gumballActive: false, gumballAnchorId: null, activeUtility: "select", selectionCleared: true };
const picked: LeftoverWorldSelectionOverlayV1 = { ids: ["a"], hoveredId: null, gumballActive: false, gumballAnchorId: "a" };

describe("the overlay covers the guest selection lane only until the lane answers", () => {
  test("an Escape clear keeps covering a lane that still holds the old selection", () => {
    const covering = leftoverWorldOverlayCoveringSelectionV1(cleared, ["a", "b"], ["a", "b"]);
    expect(mergeWorldSelectionWithLeftoverV1({ ids: ["a", "b"] }, covering).ids).toEqual([]);
  });

  test("a selection another surface writes after the clear is not hidden by the clear", () => {
    const covering = leftoverWorldOverlayCoveringSelectionV1(cleared, [], ["beam", "ipe", "casement"]);
    expect(mergeWorldSelectionWithLeftoverV1({ ids: ["beam", "ipe", "casement"] }, covering).ids).toEqual(["beam", "ipe", "casement"]);
    expect(covering?.activeUtility).toBe("select");
  });

  test("a pick overlay is replaced by whatever the lane answers with, and covers an unanswered lane", () => {
    expect(mergeWorldSelectionWithLeftoverV1({ ids: [] }, leftoverWorldOverlayCoveringSelectionV1(picked, [], [])).ids).toEqual(["a"]);
    expect(mergeWorldSelectionWithLeftoverV1({ ids: ["b"] }, leftoverWorldOverlayCoveringSelectionV1(picked, [], ["b"])).ids).toEqual(["b"]);
  });

  test("an overlay without a selection half and no overlay stay as they are", () => {
    const hover = { ...picked, ids: [], hoveredId: "x" };
    expect(leftoverWorldOverlayCoveringSelectionV1(hover, [], ["z"])).toBe(hover);
    expect(leftoverWorldOverlayCoveringSelectionV1(null, [], ["z"])).toBeNull();
  });
});
