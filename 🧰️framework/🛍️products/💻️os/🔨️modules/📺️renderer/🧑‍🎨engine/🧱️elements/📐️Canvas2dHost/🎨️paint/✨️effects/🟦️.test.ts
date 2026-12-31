import { describe, expect, it } from "vitest";
import { effectSpread } from "@semio-tech/framework/pixels/compositing";
import { effectOutsets } from "./🟦️.ts";

describe("effect outsets", () => {
  it("includes blur and directional shadows", () => {
    expect(effectOutsets({ blur: 1.2 })).toEqual([4, 4, 4, 4]);
    const effect = { blur: 1, shadow: { dx: 5, dy: -2, blur: 1, color: [0, 0, 0, 1] as const } };
    expect(effectOutsets(effect)).toEqual([3, 9, 12, 5]);
    expect(Math.max(...effectOutsets(effect))).toBe(effectSpread(effect));
  });
  it("includes fractional offsets", () => {
    const effect = { blur: 0.1, shadow: { dx: -0.25, dy: 0.75, blur: 0.5, color: [0, 0, 0, 1] as const } };
    expect(effectOutsets(effect)).toEqual([4, 3, 4, 5]);
    expect(Math.max(...effectOutsets(effect))).toBe(effectSpread(effect));
  });
});
