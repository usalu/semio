// 🎯️ The three committed outcomes as one roster.

import { describe, expect, it } from "bun:test";

import build from "../../🖨️additive-build-volume/🧪️tests/🧫️fixtures/🧩️example/🔣️.json";
import trailer from "../../🚛️loaded-container/🧪️tests/🧫️fixtures/🧩️example/🔣️.json";
import pallet from "../../📦️mixed-carton-pallet/🧪️tests/🧫️fixtures/🧩️example/🔣️.json";

const outcomes = [pallet, trailer, build];

describe("nest3d example outcomes", () => {
  it("is the roster the subset declares, in picker order, with its own seeds", () => {
    expect(outcomes.map((outcome) => outcome.example)).toEqual(["mixed-carton-pallet", "loaded-container-unload-order", "additive-build-volume"]);
    expect(new Set(outcomes.map((outcome) => outcome.seed)).size).toBe(outcomes.length);
  });

  it.each(outcomes)("$example places no more than it has", (outcome) => {
    expect(outcome.placed).toBeLessThanOrEqual(outcome.copies);
    expect(outcome.pinned).toBeLessThanOrEqual(outcome.placed);
    expect(outcome.fillRatio).toBeGreaterThan(0);
    expect(outcome.fillRatio).toBeLessThanOrEqual(1);
  });
});
