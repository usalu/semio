// 🧪️ Example `leather-hide` — irregular hide, grades, defects, remnant and part-in-hole candidates.

import { describe, expect, it } from "bun:test";

import { bounds, contourRing } from "../../../🧪️tests/🧰️support/🟦️.ts";
import { document, ID } from "../../🟦️.ts";

describe("leather-hide", () => {
  it("has defects, quality grades, holes and a rectangular remnant", () => {
    const problem = document() as unknown as import("../../../🧪️tests/🧰️support/🟦️.ts").Problem;
    expect(ID).toBe("leather-hide");
    const hide = problem.stock.find((stock) => stock.id === "hide")!;
    expect(hide.holes.length).toBeGreaterThan(0);
    expect(hide.zones.some((zone) => zone.kind === "Defect")).toBe(true);
    const grades = hide.zones.flatMap((zone) => (zone.kind === "Defect" ? [] : [zone.kind.Quality.grade]));
    expect(new Set(grades)).toEqual(new Set([1, 2]));
    expect(problem.parts.some((part) => part.minimumGrade !== undefined)).toBe(true);
    expect(problem.parts.some((part) => part.minimumGrade === undefined)).toBe(true);
    expect(problem.stock.some((stock) => stock.remnant && "Rectangle" in (stock.outline as object))).toBe(true);
  });

  it("offers a hole large enough to take another part", () => {
    const problem = document() as unknown as import("../../../🧪️tests/🧰️support/🟦️.ts").Problem;
    expect(problem.rules.partInHole).toBe(true);
    const holes = problem.parts.flatMap((part) => part.holes.map((hole) => bounds(contourRing(hole))));
    const fob = bounds(contourRing(problem.parts.find((part) => part.id === "key-fob")!.outline));
    const spacing = problem.rules.spacing;
    expect(holes.some(([width, height]) => width >= fob[0] + 2 * spacing && height >= fob[1] + 2 * spacing)).toBe(true);
  });
});
