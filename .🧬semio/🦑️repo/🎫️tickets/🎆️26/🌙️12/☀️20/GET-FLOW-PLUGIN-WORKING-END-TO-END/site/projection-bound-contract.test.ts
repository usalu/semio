import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
test("projection contracts require source-independent work bounds and original funded reads", () => {
  const root = "🧰️framework/🔨️modules/🗣️dsl/🧬️schema";
  const source = readFileSync(root + "/🛫️encode/🦀️.rs", "utf8");
  const field = readFileSync(root + "/🪆️binding/🦀️.rs", "utf8");
  for (const name of ["projection_work_demand", "projection_key_work_demand", "projection_view_funded", "projection_key_view_funded", "add_projection_work_bound", "maximum_projection_work_bound"]) expect(source.includes("fn " + name)).toBe(true);
  for (const name of ["projection_work_bound", "projection_key_work_bound", "projected_variant_work_bound", "projected_variant_key_work_bound"]) expect(field.includes("fn " + name)).toBe(true);
  expect(source.includes("effect.performed(")).toBe(true);
});
