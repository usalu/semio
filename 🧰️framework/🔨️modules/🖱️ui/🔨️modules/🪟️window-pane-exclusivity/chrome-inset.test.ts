/** 🛗️ A docked surface bar ends above the chrome rows lying over its surface, checked against a pixel-row scan. */
import { describe, expect, test } from "vitest";
import cases from "./chrome-inset.cases.json";
import { windowBottomChromeInsetPx, type WindowRectV1 } from "./🟦️.ts";

const oracle = (surface: WindowRectV1, chrome: readonly WindowRectV1[]) => {
  const middle = (surface.top + surface.bottom) / 2;
  for (let pixel = surface.top; pixel < surface.bottom; pixel += 0.25) {
    if (chrome.some(row => row.top <= pixel && row.bottom > Math.max(pixel, middle) && row.right > surface.left && row.left < surface.right)) return surface.bottom - pixel;
  }
  return 0;
};

describe("window bottom chrome inset", () => {
  for (const entry of cases.cases) test(entry.name, () => {
    expect(windowBottomChromeInsetPx(entry.surface, entry.chrome)).toBe(entry.insetPx);
    expect(oracle(entry.surface, entry.chrome)).toBe(entry.insetPx);
  });
});
