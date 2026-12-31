// 🧪️ The Curve example uses the shared nontrivial authored plan.
import { expect, it } from "bun:test";
import { document, ID } from "../../🟦️.ts";
import expected from "../🧫️fixtures/🔣️.json" with { type: "json" };
it("keeps a bent target, two kinds and pinned and free copies", () => {
  const plan = document().rules.linear!;
  expect(ID).toBe("curved-rails");
  expect(plan.curve.length).toBeGreaterThan(2);
  expect(new Set(plan.elements.map((row) => row.partId)).size).toBe(2);
  expect(plan.elements.some((row) => row.pinnedDistance !== undefined)).toBe(true);
  expect(plan.elements.some((row) => row.pinnedDistance === undefined)).toBe(true);
  expect(plan.gap).toBe(expected.gap);
});
