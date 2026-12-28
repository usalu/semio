import { expect, test } from "bun:test";
import { cargoLockReachableEquivalentV1 } from "../🟦️.ts";
import cases from "./🔣️.json" with { type: "json" };

for (const { label, reference, candidate, equivalent } of cases) {
  test(label, () => {
    expect(cargoLockReachableEquivalentV1(reference, candidate, "picture")).toBe(equivalent);
    expect(cargoLockReachableEquivalentV1(candidate, reference, "picture")).toBe(equivalent);
  });
}
