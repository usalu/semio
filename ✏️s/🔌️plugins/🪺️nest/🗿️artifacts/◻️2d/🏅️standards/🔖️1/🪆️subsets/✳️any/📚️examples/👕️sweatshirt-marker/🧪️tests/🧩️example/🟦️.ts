// 🧪️ Example `sweatshirt-marker` — arcs, cubics, mirrored pairs and nap-safe half turns on one strip.

import { describe, expect, it } from "bun:test";

import { document, ID } from "../../🟦️.ts";

describe("sweatshirt-marker", () => {
  it("is a curved strip problem", () => {
    const problem = document() as unknown as import("../../../🧪️tests/🧰️support/🟦️.ts").Problem;
    expect(ID).toBe("sweatshirt-marker");
    expect(problem.rules.objective).toBe("MinimiseExtent");
    const kinds = new Set(problem.parts.flatMap((part) => part.outline.segments.flatMap((segment) => Object.keys(segment))));
    expect([...kinds].sort()).toEqual(["Arc", "Cubic", "Line"]);
    expect(problem.parts.some((part) => part.mirrorable)).toBe(true);
    for (const part of problem.parts) expect(part.orientation).toEqual({ Step: { degrees: 180 } });
  });
});
