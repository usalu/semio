/** 🚧️ Law of the navbar scroll rail on the neutral rail fixture. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { navbarRailSpanV1 } from "./🟦️.tsx";

const fixture = JSON.parse(readFileSync(resolve(import.meta.dirname, "rail.cases.json"), "utf8")) as { cases: { width: number; panels: [number, number][]; centered: number; reserved: number; span: [number, number] }[] };

describe("🚧️ the navbar scroll rail stays clear of a panel at the band's start", () => {
  for (const { width, panels, centered, reserved, span } of fixture.cases)
    it(`${width} with panels ${JSON.stringify(panels)}`, () => {
      const rail = navbarRailSpanV1(width, panels.map(([left, right]) => ({ left, right })), centered, reserved);
      expect([rail.left, rail.right]).toEqual([span[0], expect.closeTo(span[1], 6)]);
      for (const [left, right] of panels) expect(left > 1 || rail.left >= right).toBe(true);
    });
});
