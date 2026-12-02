import { describe, expect, test } from "bun:test";
import { leftoverWorldOverlayCoveringSelectionV1, mergeWorldSelectionWithLeftoverV1, world3dSelectionForDeclaredGranularity, type LeftoverWorldSelectionOverlayV1 } from "../../🔗️instance-selection/🟦️.ts";
import fixture from "./declared-granularity.json";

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

test("the scene granularity drives picking and projects the canonical sub-element selection", () => {
  for (const { granularity, selection, expected } of fixture.cases) {
    const result = world3dSelectionForDeclaredGranularity(selection, granularity, fixture.instances, []);
    expect(result.selectionMode).toBe(granularity);
    expect(result.targets).toEqual({ [granularity]: true, exclusive: true });
    expect(result.activeObjectId).toBe(expected.activeObjectId);
    expect(result.componentIds).toEqual(expected.componentIds);
    expect(result.hoveredComponent).toEqual(expected.hoveredComponent);
  }
  const explicit = { targets: { mesh: true } };
  expect(world3dSelectionForDeclaredGranularity(explicit, "face", fixture.instances, [])).toBe(explicit);
  const objectSelection = { ids: ["beam"] };
  expect(world3dSelectionForDeclaredGranularity(objectSelection, "object", fixture.instances, [])).toBe(objectSelection);
});
