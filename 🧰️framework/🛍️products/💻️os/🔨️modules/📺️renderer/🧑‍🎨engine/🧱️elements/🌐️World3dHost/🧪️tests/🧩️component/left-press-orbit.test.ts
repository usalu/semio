import { describe, expect, test } from "bun:test";
import { world3dLeftPressOrbits, world3dLeftReleaseIsDrag, world3dMarqueeCommitsMerge, world3dMarqueeMethod, world3dSelectionUtility } from "../../🔗️instance-selection/🟦️.ts";

const plain = { shiftKey: false, ctrlKey: false, metaKey: false };

describe("world left press", () => {
  test("a plain press orbits with no utility and with the transform gumball armed", () => {
    expect(world3dLeftPressOrbits(plain, {})).toBe(true);
    expect(world3dLeftPressOrbits(plain, { activeUtility: null })).toBe(true);
    expect(world3dLeftPressOrbits(plain, { activeUtility: "transform" })).toBe(true);
  });

  test("a merge modifier or a utility that owns the left button starts a marquee instead", () => {
    for (const modifier of ["shiftKey", "ctrlKey", "metaKey"] as const) expect(world3dLeftPressOrbits({ ...plain, [modifier]: true }, {})).toBe(false);
    for (const activeUtility of ["select", "selectMarquee", "selectLasso", "fill", "worldRelocate", "brush", "volumeBrush", "surfaceBrush"]) expect(world3dLeftPressOrbits(plain, { activeUtility })).toBe(false);
    for (const activeUtility of ["terrainRaise", "terrainRamp", "terrainMovePosition"]) expect(world3dLeftPressOrbits(plain, { activeUtility, primaryCaptured: true })).toBe(false);
    expect(world3dLeftPressOrbits(plain, { activeUtility: "terrainMeasure", primaryCaptured: false })).toBe(true);
    expect(world3dLeftPressOrbits(plain, { paintMode: true })).toBe(false);
    expect(world3dLeftPressOrbits(plain, { paintMode: true, paintOnModel: true })).toBe(false);
    expect(world3dLeftPressOrbits(plain, { activeUtility: "brush", paintMode: true, paintOnModel: false })).toBe(true);
    expect(world3dLeftPressOrbits(plain, { engagementSessionActive: true })).toBe(false);
    expect(world3dLeftPressOrbits({ ...plain, altKey: true }, { engagementSessionActive: true })).toBe(true);
  });

  test("one finger orbits under the plain select tool and draws under the explicit marquee tools", () => {
    const finger = { ...plain, pointerType: "touch" };
    expect(world3dLeftPressOrbits(finger, { activeUtility: "select" })).toBe(true);
    expect(world3dLeftPressOrbits({ ...plain, pointerType: "mouse" }, { activeUtility: "select" })).toBe(false);
    expect(world3dLeftPressOrbits({ ...plain, pointerType: "pen" }, { activeUtility: "select" })).toBe(false);
    for (const activeUtility of ["selectMarquee", "selectLasso", "fill", "brush"]) expect(world3dLeftPressOrbits(finger, { activeUtility })).toBe(false);
    expect(world3dLeftPressOrbits(finger, { activeUtility: "select", engagementSessionActive: true })).toBe(false);
  });

  test("a release more than the drag threshold away is an orbit drag, not a pick", () => {
    expect(world3dLeftReleaseIsDrag(10, 10, 12, 11)).toBe(false);
    expect(world3dLeftReleaseIsDrag(10, 10, 20, 10)).toBe(true);
  });
});

describe("world marquee commit", () => {
  test("a merge that empties the selection commits, an unchanged or absent merge does not", () => {
    expect(world3dMarqueeCommitsMerge([], ["a", "b"])).toBe(true);
    expect(world3dMarqueeCommitsMerge(["a"], ["a", "b"])).toBe(true);
    expect(world3dMarqueeCommitsMerge(["b", "a"], ["a", "b"])).toBe(false);
    expect(world3dMarqueeCommitsMerge([], undefined)).toBe(false);
    expect(world3dMarqueeCommitsMerge(null, ["a"])).toBe(false);
    expect(world3dMarqueeCommitsMerge([1, 2], [2])).toBe(true);
  });
});

describe("world selection utilities", () => {
  test("select and selectMarquee draw a rectangle, selectLasso a polygon, and any other utility is no selection drag", () => {
    expect(["select", "selectMarquee", "selectLasso", "fill", "brush", null, undefined].map(world3dSelectionUtility)).toEqual([true, true, true, false, false, false, false]);
    expect(world3dMarqueeMethod("select", "lasso")).toBe("rectangle");
    expect(world3dMarqueeMethod("selectMarquee", undefined)).toBe("rectangle");
    expect(world3dMarqueeMethod("selectLasso", "rectangle")).toBe("lasso");
  });

  test("without an armed selection utility the recorded method decides and a rectangle is the default", () => {
    expect(world3dMarqueeMethod(undefined, "lasso")).toBe("lasso");
    expect(world3dMarqueeMethod("transform", undefined)).toBe("rectangle");
    expect(world3dMarqueeMethod(null, undefined)).toBe("rectangle");
  });
});
