/** 🔮️ Checks the language-neutral containment cases against polygon-clipping. */
import polygonClipping, { type Pair } from "polygon-clipping";
import { describe, expect, it } from "vitest";
import law from "../🧫️fixtures/window-containment.json" with { type: "json" };

describe("authored opening containment", () => {
  it("agrees with polygon difference", () => {
    for (const row of law.cases) {
      const ring = (points: number[][]): Pair[] => points.map(([x, y]) => [x!, y!]);
      const outside = polygonClipping.difference([ring(row.window)], [ring(row.host)]);
      expect(outside.length === 0, row.id).toBe(row.contained);
    }
  });
});
