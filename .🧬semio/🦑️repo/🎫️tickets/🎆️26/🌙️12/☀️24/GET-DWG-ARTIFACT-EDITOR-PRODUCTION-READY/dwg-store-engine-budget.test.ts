import { expect, test } from "bun:test";
import { limitsMeasureCrateV1, limitsReadCrateV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
import fixture from "./dwg-store-engine-budget.json" with { type: "json" };

for (const { manifest, package: name, sourceBytes } of fixture) test(`${name} fits the declared release boundary`, async () => {
  const root = process.cwd();
  const crate = limitsReadCrateV1(root, manifest);
  expect(crate?.name).toBe(name);
  if (!crate) throw new Error(`The crate manifest is missing: ${manifest}`);
  const measured = await limitsMeasureCrateV1(root, crate, { kinds: ["lib", "build"] });
  expect(measured.source.bytes.limit).toBe(sourceBytes);
  expect(measured.source.bytes.value).toBeLessThanOrEqual(sourceBytes);
});
