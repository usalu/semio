import { describe, expect, test } from "bun:test";
import { advanceWorldOverlayCoverV1, forgetDroppedWorldPickV1, leftoverOverlayCarryingSelectionV1, leftoverWorldWindowOverlayV1, publishLeftoverWorldSelectionV1, worldCommandSelectionV1, leftoverWorldOverlayCoveringSelectionV1, mergeWorldSelectionWithLeftoverV1, world3dSelectionForDeclaredGranularity, type LeftoverWorldSelectionOverlayV1 } from "../../🔗️instance-selection/🟦️.ts";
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

  test("component answers retire a stale cover with unchanged object ids", () => {
    const overlay = { ...picked, ids: ["doc.a.face.0"] };
    const first = advanceWorldOverlayCoverV1(null, overlay, [], false, []);
    expect(first.covering?.ids).toEqual(["doc.a.face.0"]);
    const answered = advanceWorldOverlayCoverV1(first.cover, overlay, [], false, ["doc.a.face.0", "doc.b.face.0"]);
    expect(answered.covering?.ids).toEqual([]);
    expect(mergeWorldSelectionWithLeftoverV1({ ids: [], componentSelectionIds: ["doc.a.face.0", "doc.b.face.0"] }, answered.covering).componentSelectionIds).toEqual(["doc.a.face.0", "doc.b.face.0"]);
  });

  const pane = () => {
    let cover: ReturnType<typeof advanceWorldOverlayCoverV1>["cover"] | null = null;
    return (overlay: LeftoverWorldSelectionOverlayV1 | null, guestIds: string[], expired = false) => {
      const advanced = advanceWorldOverlayCoverV1(cover, overlay, guestIds, expired);
      cover = advanced.cover;
      return mergeWorldSelectionWithLeftoverV1({ ids: guestIds }, advanced.covering).ids;
    };
  };

  for (const emptied of ["Escape", "Clear Selection", "delete", "undo"]) {
    test(`${emptied} with one selected object empties the pane: an answered pick stays retired`, () => {
      const shown = pane();
      expect(shown(picked, [])).toEqual(["a"]);
      expect(shown(picked, ["a"])).toEqual(["a"]);
      expect(shown(picked, [])).toEqual([]);
      expect(shown(picked, [])).toEqual([]);
    });
  }

  test("a pick the guest never answers gives way to the guest's state once the cover expires", () => {
    const shown = pane();
    expect(shown(picked, [])).toEqual(["a"]);
    expect(shown(picked, [], true)).toEqual([]);
    expect(shown(picked, [])).toEqual([]);
  });

  test("a second pick while the first cover is open follows the guest to the second object", () => {
    const shown = pane();
    const second: LeftoverWorldSelectionOverlayV1 = { ...picked, ids: ["b"], gumballAnchorId: "b" };
    expect(shown(picked, [])).toEqual(["a"]);
    expect(shown(second, [])).toEqual(["b"]);
    expect(shown(second, ["a"])).toEqual(["a"]);
    expect(shown(second, ["b"])).toEqual(["b"]);
  });

  test("a command names only ids the guest holds", () => {
    expect(worldCommandSelectionV1({ ids: ["a"] }, []).ids).toEqual([]);
    expect(worldCommandSelectionV1({ ids: ["b"], gumballSelectionIds: ["b"] }, ["a"])).toEqual({ ids: [], gumballSelectionIds: undefined });
    expect(worldCommandSelectionV1({ ids: ["a"] }, ["a"]).ids).toEqual(["a"]);
  });

  test("a hover after the guest dropped the pick carries no ids back", () => {
    const hover: LeftoverWorldSelectionOverlayV1 = { ids: [], hoveredId: "a", gumballActive: false, gumballAnchorId: null };
    const window = { kind: "window", windowId: "forget" } as const;
    publishLeftoverWorldSelectionV1(picked, window);
    forgetDroppedWorldPickV1("forget", [], []);
    expect(leftoverWorldWindowOverlayV1("forget")?.ids).toEqual(["a"]);
    forgetDroppedWorldPickV1("forget", ["a"], []);
    expect(leftoverOverlayCarryingSelectionV1(hover, leftoverWorldWindowOverlayV1("forget")).ids).toEqual([]);
    publishLeftoverWorldSelectionV1(null, { kind: "allWindows" });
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
