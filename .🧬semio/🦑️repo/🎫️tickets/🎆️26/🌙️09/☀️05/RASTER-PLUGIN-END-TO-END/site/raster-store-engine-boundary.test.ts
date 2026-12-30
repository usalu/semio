import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import fixture from "./raster-store-engine-boundary.json" with { type: "json" };
import { repositoryCargoArtifactSourceBoundaryV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🟦️.ts";
import { cargoSourceBoundaryExcessV1, effectiveCargoSourceBoundaryV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";

test("the Store engine boundary honors both authored and unit-specific limits", async () => {
  const workspace = new URL("../../../../../../../../", import.meta.url);
  const toml = Bun.TOML.parse(await readFile(new URL(fixture.unit.manifest, workspace), "utf8")) as {
    package: { metadata: { semio: { "rust-source-boundary": { maxSourceBytes: number; maxSourceFiles: number; maxActiveLines: number } } } };
  };
  const declared = toml.package.metadata.semio["rust-source-boundary"];
  const measured = fixture.observed;
  const policy = repositoryCargoArtifactSourceBoundaryV1();
  expect(policy.maxSourceBytes).toBe(fixture.defaultLimit);
  expect(cargoSourceBoundaryExcessV1(policy, measured)).toContain("bytes");
  const effective = effectiveCargoSourceBoundaryV1(policy, declared, fixture.unit);
  expect(effective).toEqual({ version: 1, maxSourceBytes: fixture.defaultLimit, maxSourceFiles: fixture.fileLimit, maxActiveLines: fixture.lineLimit });
  expect(cargoSourceBoundaryExcessV1(effective, measured)).toContain("bytes");
  const permitted = effectiveCargoSourceBoundaryV1(policy, { ...declared, maxSourceBytes: fixture.unitLimit }, fixture.unit);
  expect(permitted.maxSourceBytes).toBe(fixture.unitLimit);
  expect(cargoSourceBoundaryExcessV1(permitted, measured)).toEqual([]);
  const sources = await Promise.all(fixture.files.map((file) => readFile(new URL(file, workspace))));
  expect(sources.reduce((sum, source) => sum + source.length, 0)).toBeLessThanOrEqual(effective.maxSourceBytes);
  expect(effectiveCargoSourceBoundaryV1(policy, declared, { ...fixture.unit, kind: "test" }).maxSourceBytes).toBe(fixture.defaultLimit);
  expect(effectiveCargoSourceBoundaryV1(policy, { ...declared, maxSourceBytes: fixture.defaultLimit }, fixture.unit).maxSourceBytes).toBe(fixture.defaultLimit);
});
