import { expect, test } from "bun:test";
import { loadDevContribution, resolveDevContributionFile } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts";
import { distributionGraphEngineSelectionV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🧩️engines/🟦️.ts";
test("forms contribution resolves its owned build and entry without a nonexistent site", () => {
  const row = loadDevContribution(process.cwd(), { devContribution: "✏️s/🧑‍💻dev/🎭️variants/📋️forms/🧬️schema/🔣️.json" });
  expect(row).toBeDefined();
  expect(row!.site).toBeUndefined();
  expect(resolveDevContributionFile(process.cwd(), row!.viteConfig, row!.ownerRoot)).toEndWith("🟦️.ts");
  expect(resolveDevContributionFile(process.cwd(), row!.browserEntry, row!.ownerRoot)).toEndWith("🟦️.ts");
  expect(distributionGraphEngineSelectionV1(row!.site, row!.engines).selected).toBeUndefined();
});
