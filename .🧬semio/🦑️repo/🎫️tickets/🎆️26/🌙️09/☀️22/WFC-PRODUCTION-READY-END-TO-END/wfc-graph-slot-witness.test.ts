import { describe, expect, test } from "bun:test";
import { SlotWitness, slotWindowKey } from "./wfc-graph-slot-witness";

describe("virtual graph slot witness", () => {
  test("collects overlapping windows in index order for 2D and 3D", () => {
    for (const dimensions of [2, 3] as const) {
      const witness = new SlotWitness(dimensions, 2);
      const a = { index: 0, id: "slot-a", geometry: dimensions === 2 ? "(0, 1) 2 × 3" : "(0, 1, 2) 3 × 4 × 5" };
      const b = { index: 1, id: "slot-b", geometry: dimensions === 2 ? "(-1, 2) 1 × 1" : "(-1, 2, 3) 1 × 1 × 1" };
      witness.add([b]); witness.add([a, b]);
      expect(witness.complete()).toEqual([a, b]);
    }
    expect(slotWindowKey("wfc3d")).toBe("wfc-wfc3d-artifact.slots");
  });
  test("rejects incomplete, repeated, conflicting and malformed rows", () => {
    const witness = new SlotWitness(2, 2);
    const row = { index: 0, id: "a", geometry: "(0, 0) 1 × 1" };
    witness.add([row]);
    expect(() => witness.complete()).toThrow();
    expect(() => witness.add([row, row])).toThrow();
    expect(() => witness.add([{ ...row, geometry: "(1, 0) 1 × 1" }])).toThrow();
    expect(() => witness.add([{ ...row, index: 1 }])).toThrow();
    expect(() => witness.add([{ ...row, index: 1, id: "b", geometry: "bad" }])).toThrow();
  });
});
