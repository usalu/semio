// 🧪️ Example `cabinet-panels` — rectangles only, grain respected by half turns, guillotine rules.

import { describe, expect, it } from "bun:test";

import { document, ID } from "../../🟦️.ts";

describe("cabinet-panels", () => {
  it("is a rectangular guillotine problem with grain-safe rotations", () => {
    const problem = document() as unknown as import("../../../🧪️tests/🧰️support/🟦️.ts").Problem;
    expect(ID).toBe("cabinet-panels");
    expect(problem.rules.guillotine).toBe(true);
    expect(problem.stock.every((stock) => typeof stock.outline === "object" && "Rectangle" in stock.outline)).toBe(true);
    expect(problem.stock.some((stock) => stock.remnant)).toBe(true);
    for (const part of problem.parts) {
      expect(part.outline.segments.every((segment) => "Line" in segment)).toBe(true);
      if (part.grainDegrees !== undefined) expect(part.orientation).toEqual({ Step: { degrees: part.grainDegrees === 90 ? 90 : 180 } });
      expect(part.group).toBeUndefined();
    }
  });
});
