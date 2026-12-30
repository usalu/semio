/** 🛗️ A docked surface bar ends above the chrome rows lying over its surface, checked against a pixel-row scan. */
import { describe, expect, test } from "vitest";
import cases from "./chrome-inset.cases.json";
import { windowBottomChromeInsetPx, type WindowRectV1 } from "./🟦️.ts";

const oracle = (surface: WindowRectV1, chrome: readonly WindowRectV1[]) => {
  for (let y = Math.floor((surface.top + surface.bottom) / 2) + 1; y < surface.bottom; y++) if (chrome.some((row) => row.top === y && row.bottom > row.top && row.right > surface.left && row.left < surface.right)) return surface.bottom - y;
  return 0;
};

describe("window bottom chrome inset", () => {
  for (const entry of cases.cases) test(entry.name, () => {
    expect(windowBottomChromeInsetPx(entry.surface, entry.chrome)).toBe(entry.insetPx);
    expect(oracle(entry.surface, entry.chrome)).toBe(entry.insetPx);
  });
});
