// 🧭️ three.js is the oracle for the edge bar rotation: it must take +x onto every committed direction, which is what the
// Rust scene builder's quaternion is checked to do with the same vector.

import { describe, expect, it } from "bun:test";
import { Quaternion, Vector3 } from "three";
import law from "../../🧫️fixtures/🧭️rotation.json";

describe("wfc3d edge rotation vector", () => {
  it.each(law.cases)("turns +x onto $direction", ({ direction }) => {
    const target = new Vector3(...(direction as [number, number, number]));
    expect(target.length()).toBeCloseTo(1, 9);
    const turned = new Vector3(1, 0, 0).applyQuaternion(new Quaternion().setFromUnitVectors(new Vector3(1, 0, 0), target));
    expect(turned.distanceTo(target)).toBeLessThan(law.tolerance);
  });
});
