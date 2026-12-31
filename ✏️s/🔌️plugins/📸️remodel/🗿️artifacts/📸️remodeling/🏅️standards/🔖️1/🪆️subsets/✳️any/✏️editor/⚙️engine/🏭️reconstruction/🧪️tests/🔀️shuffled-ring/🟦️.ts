/** 🔀️ The premise of the shuffled-ring fixture with d3-array: every stride is coprime to its ring, and a shared view reaches the required partners. */
import { expect, test } from "bun:test";
import { range } from "d3-array";
import law from "../🧫️fixtures/🔀️shuffled-ring.json";

const LANDMARKS = 1_200;

test("the shuffle is a permutation and enough pictures share a view", () => {
  for (const pictures of law.pictures) {
    const places = range(pictures).map((picture) => (picture * law.stride) % pictures);
    expect(new Set(places).size).toBe(pictures);
    const sharing = range(1, pictures).filter((apart) => Math.min(apart, pictures - apart) * LANDMARKS <= law.sharedViewLandmarks * pictures);
    expect(sharing.length).toBeGreaterThanOrEqual(law.minimumPartners);
  }
});
