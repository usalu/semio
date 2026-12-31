/** 🧩️ Checks the retained work hooks stay wired through both dispatch boundaries. */
import { test, expect } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
const plugin = resolve(import.meta.dir, "../../../../../../..", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command");
test("the initiating grant and mounted owner reach the boxed work", async () => {
  const contract = await readFile(resolve(plugin, "🔖️checkpoint-and-work-contract/🦀️.rs"), "utf8");
  const driver = await readFile(resolve(plugin, "🧵️retained-command-job/🦀️.rs"), "utf8");
  const boxed = contract.slice(contract.indexOf("impl<A: ArtifactApp> ArtifactCommandWork<A> for Box"), contract.indexOf("pub struct BoundedArtifactCommandWork"));
  expect(contract).toMatch(/fn admitted_work_demands[\s\S]*?self\.work_demands\(input, cx\.retained_grant\(\)\.maximum_copy_bytes\)/);
  expect(boxed).toMatch(/fn admitted_work_demands[\s\S]*?\(\*\*self\)\.admitted_work_demands\(input, cx\)/);
  expect(boxed).toMatch(/fn close_step_with_instance_owner[\s\S]*?\(\*\*self\)\.close_step_with_instance_owner\(owner, cx\)/);
  expect((driver.match(/work\.close_step_with_instance_owner\(self\.producer_instance_operation_owner\.as_ref\(\),cx\)/g) ?? []).length).toBe(2);
  expect(driver).toContain("work.admitted_work_demands(&input, cx)");
});
