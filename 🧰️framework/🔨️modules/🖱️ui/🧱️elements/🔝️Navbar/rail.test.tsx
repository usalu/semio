/** 🚧️ The centered navbar rail uses the free band on the neutral geometry fixture. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { navbarCenteredLeftV1, navbarFreeBandV1 } from "./🟦️.tsx";

const fixture = JSON.parse(readFileSync(resolve(import.meta.dirname, "rail.cases.json"), "utf8")) as { cases: { width: number; occupied: [number, number][]; centered: number; band: [number, number]; left: number }[] };

describe("🚧️ navbar centered controls avoid occupied chrome", () => {
  for (const { width, occupied, centered, band, left } of fixture.cases)
    it(`${width} with occupied ${JSON.stringify(occupied)}`, () => {
      const free = navbarFreeBandV1(width, occupied.map(([left, right]) => ({ left, right })));
      expect([free.left, free.right]).toEqual(band);
      expect(navbarCenteredLeftV1(width, free, centered)).toBe(left);
      for (const [start, end] of occupied) expect(end <= free.left || start >= free.right).toBe(true);
    });
});
