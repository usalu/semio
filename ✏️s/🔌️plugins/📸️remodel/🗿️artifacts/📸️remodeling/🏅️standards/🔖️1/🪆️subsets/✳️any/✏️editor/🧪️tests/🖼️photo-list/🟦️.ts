/** 🖼️ Independent check of `🧫️fixtures/🖼️photo-list`: every toggle step is the symmetric difference of the step before (d3-array). */
import { difference, intersection, union } from "d3-array";
import { describe, expect, it } from "vitest";
import corpus from "../../🧫️fixtures/🖼️photo-list/🔣️.json" with { type: "json" };

describe("photo list vectors", () => {
  it("toggles by symmetric difference", () => {
    let excluded = new Set<number>();
    for (const step of corpus.toggles) {
      const one = [step.toggle];
      excluded = new Set(difference(union(excluded, one), intersection(excluded, one)));
      expect([...excluded].sort()).toEqual(step.excluded);
    }
  });
});
