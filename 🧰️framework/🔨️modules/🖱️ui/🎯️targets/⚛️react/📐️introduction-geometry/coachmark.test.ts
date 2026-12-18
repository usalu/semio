/** 💬️ The introduction bubble never covers the target it explains or any control of it, at every step and every viewport of the design brief; the rows are the shared fixture, the overlap is recomputed here by an independent centre-distance test. */
import { describe, expect, it } from "vitest";
import cases from "../../../🧬️schema/💬️introduction-coachmark/🧫️cases.json";
import constants from "../../../🧬️schema/💬️introduction-coachmark/🧮️values.json";
import { INTRODUCTION_COACHMARK, growIntroductionRect, introductionRectsOverlap, introductionSheetScrollDelta, introductionSpotlightRect, placeIntroductionCoachmark, type IntroductionRect } from "./🟦️.ts";

const crosses = (a: IntroductionRect, b: IntroductionRect): boolean => Math.abs(a.left + a.width / 2 - (b.left + b.width / 2)) < (a.width + b.width) / 2 && Math.abs(a.top + a.height / 2 - (b.top + b.height / 2)) < (a.height + b.height) / 2;
const shifted = (rect: IntroductionRect, by: number): IntroductionRect => ({ ...rect, top: rect.top + by });

describe("introduction coachmark constants", () => {
  it("read the shared schema", () => {
    expect(INTRODUCTION_COACHMARK).toEqual(constants);
    expect(constants.arrowPx).toBe(12);
    expect(constants.sheetMaxHeightRatio).toBe(0.38);
  });
});

describe("the bubble never covers its target", () => {
  for (const layout of cases.cases) {
    for (const entry of layout.steps) {
      it(`${layout.id} ${entry.step}`, () => {
        const { viewport, box, bottomInset, topInset } = layout;
        if (entry.target === null) {
          const placed = placeIntroductionCoachmark({ viewport, box, spotlight: null, bottomInset });
          expect(placed.arrow).toBeNull();
          expect(placed.mode).toBe(viewport.width < constants.sheetBelowWidthPx ? "sheet" : "center");
          return;
        }
        const target = entry.target;
        const spotlight = introductionSpotlightRect(target.rect, viewport.height, { heading: null, controls: target.controls });
        expect(spotlight).toEqual(growIntroductionRect(target.rect, constants.spotlightPadPx));
        const placed = placeIntroductionCoachmark({ viewport, box, spotlight, avoid: target.controls, bottomInset, topInset });
        const height = Math.min(box.height, placed.maxHeight);
        const rect = { top: placed.top, left: placed.left, width: placed.width, height };
        expect(rect.left).toBeGreaterThanOrEqual(0);
        expect(rect.left + rect.width).toBeLessThanOrEqual(viewport.width);
        expect(rect.top).toBeGreaterThanOrEqual(0);
        expect(rect.top + rect.height).toBeLessThanOrEqual(viewport.height - (placed.mode === "sheet" ? bottomInset : 0));
        if (placed.mode === "sheet") {
          expect(placed.side).toBeNull();
          expect(rect.height).toBeLessThanOrEqual(constants.sheetMaxHeightRatio * viewport.height + 0.001);
          const delta = introductionSheetScrollDelta(spotlight, placed.top, topInset);
          const moved = shifted(spotlight, delta);
          expect(crosses(rect, moved)).toBe(false);
          expect(moved.top).toBeGreaterThanOrEqual(topInset);
          for (const control of target.controls) expect(crosses(rect, shifted(control, delta))).toBe(false);
          expect(placed.arrow).not.toBeNull();
          return;
        }
        expect(placed.mode).toBe("anchored");
        expect(["bottom", "top", "right", "left"]).toContain(placed.side);
        expect(crosses(rect, spotlight)).toBe(false);
        expect(introductionRectsOverlap(rect, spotlight)).toBe(false);
        for (const control of target.controls) expect(crosses(rect, control)).toBe(false);
      });
    }
  }
});

describe("placement order and fallbacks", () => {
  const viewport = { width: 1440, height: 900 };
  const box = { width: 512, height: 300 };
  it("prefers below, then above, then right, then left", () => {
    expect(placeIntroductionCoachmark({ viewport, box, spotlight: { top: 100, left: 100, width: 400, height: 200 } }).side).toBe("bottom");
    expect(placeIntroductionCoachmark({ viewport, box, spotlight: { top: 600, left: 100, width: 400, height: 200 } }).side).toBe("top");
    expect(placeIntroductionCoachmark({ viewport: { width: 1440, height: 400 }, box: { width: 512, height: 300 }, spotlight: { top: 20, left: 20, width: 400, height: 360 } }).side).toBe("right");
    expect(placeIntroductionCoachmark({ viewport: { width: 1440, height: 400 }, box: { width: 512, height: 300 }, spotlight: { top: 20, left: 1000, width: 400, height: 360 } }).side).toBe("left");
  });
  it("points its arrow at the middle of the spotlight and keeps it inside the bubble", () => {
    const placed = placeIntroductionCoachmark({ viewport, box, spotlight: { top: 100, left: 0, width: 40, height: 100 } });
    expect(placed.arrow).toBe(constants.arrowInsetPx);
    const centred = placeIntroductionCoachmark({ viewport, box, spotlight: { top: 100, left: 600, width: 200, height: 100 } });
    expect(centred.left + (centred.arrow ?? 0)).toBe(700);
  });
  it("shrinks into the side with the most room when nothing fits whole", () => {
    const placed = placeIntroductionCoachmark({ viewport: { width: 1440, height: 500 }, box: { width: 512, height: 480 }, spotlight: { top: 40, left: 40, width: 1360, height: 300 } });
    expect(placed.side).toBe("bottom");
    expect(placed.maxHeight).toBeLessThanOrEqual(0.6 * 500);
  });
  it("takes the heading and the first row of controls of a tall target as its spotlight", () => {
    const target = { top: 100, left: 20, width: 600, height: 900 };
    const spotlight = introductionSpotlightRect(target, 900, { heading: { top: 100, left: 20, width: 300, height: 40 }, controls: [{ top: 160, left: 30, width: 200, height: 48 }, { top: 164, left: 300, width: 200, height: 48 }, { top: 700, left: 30, width: 200, height: 48 }] });
    expect(spotlight).toEqual({ top: 92, left: 12, width: 616, height: 128 });
  });
  it("lets a phone sheet shrink to leave a tall spotlight visible above it, but never below its minimum", () => {
    const viewport = { width: 375, height: 812 };
    const box = { width: 359, height: 400 };
    const tall = placeIntroductionCoachmark({ viewport, box, spotlight: { top: 80, left: 8, width: 359, height: 400 }, bottomInset: 56, topInset: 56 });
    expect(tall.maxHeight).toBe(812 - 56 - 56 - 16 - 400 - 12 - constants.sheetMarginPx);
    const huge = placeIntroductionCoachmark({ viewport, box, spotlight: { top: 80, left: 8, width: 359, height: 640 }, bottomInset: 56, topInset: 56 });
    expect(huge.maxHeight).toBe(constants.sheetMinHeightPx);
    const small = placeIntroductionCoachmark({ viewport, box, spotlight: { top: 80, left: 8, width: 359, height: 120 }, bottomInset: 56, topInset: 56 });
    expect(small.maxHeight).toBeCloseTo(0.38 * 812, 5);
  });
  it("moves a page only as far as it must for the sheet", () => {
    const spotlight = { top: 300, left: 8, width: 360, height: 200 };
    expect(introductionSheetScrollDelta(spotlight, 600, 56)).toBe(0);
    expect(introductionSheetScrollDelta(spotlight, 480, 56)).toBe(-32);
    expect(introductionSheetScrollDelta({ ...spotlight, top: 20 }, 600, 56)).toBe(52);
  });
});
