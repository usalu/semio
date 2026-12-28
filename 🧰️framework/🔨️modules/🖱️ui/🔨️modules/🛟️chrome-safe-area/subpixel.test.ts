/** 📏️ A corner control a fraction of a pixel outside its host still steps clear of a panel over it. */
import { describe, expect, it } from "vitest";
import { chromePanelSafeArea } from "./🟦️.tsx";

describe("chrome panel safe area", () => {
  it("yields although the measured control starts a subpixel above its host", () => {
    const affordance = { left: 902.98, top: 57.77, right: 1024, bottom: 81.77 }, host = { left: 0, top: 58, right: 1024, bottom: 771 };
    expect(chromePanelSafeArea(affordance, host, "top-right", [{ left: 654, top: 0, right: 954, bottom: 771 }], "either", -0.5)).toEqual({ inlinePx: 370, blockPx: 0 });
  });
});
