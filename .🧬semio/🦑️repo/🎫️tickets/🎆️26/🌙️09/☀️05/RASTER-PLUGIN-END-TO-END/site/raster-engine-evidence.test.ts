import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import fixture from "./raster-engine-evidence.json" with { type: "json" };
import { assertRasterEngineEvidenceV1, rasterReleaseInventoryArgsV1, rasterPreviewReadmeV1 } from "./release/engine-evidence.ts";

test("publication binds exact engine bytes, with proof exempt", () => {
  using oracle = new Database(":memory:");
  const compare = oracle.query(`
    select json_type($expected) = 'object'
      and exists (select 1 from json_each($expected))
      and not exists (
        select 1 from json_each($expected)
        where length(key) <= 5 or substr(key, -5) != '.wasm' or instr(key, '/') or instr(key, char(92))
          or type != 'text' or length(value) != 64 or value glob '*[^0-9a-f]*'
      )
      and not exists (select key, value from json_each($expected) except select key, value from json_each($actual))
      and not exists (select key, value from json_each($actual) except select key, value from json_each($expected))
      as valid
  `);
  for (const row of fixture) {
    const result = compare.get({ $expected: JSON.stringify(row.expected), $actual: JSON.stringify(row.actual) }) as { valid: number };
    expect(row.proof || result.valid === 1, row.name).toBe(row.valid);
    if (row.valid) expect(() => assertRasterEngineEvidenceV1(row.proof, row.expected, row.actual), row.name).not.toThrow();
    else expect(() => assertRasterEngineEvidenceV1(row.proof, row.expected, row.actual), row.name).toThrow();
  }
});

test("release chain requires a retained source and builds a post-Vite inventory command", () => {
  const digest = "a".repeat(64);
  expect(() => rasterReleaseInventoryArgsV1(undefined, "src", "engine", "module", "dist", "packages")).toThrow();
  expect(rasterReleaseInventoryArgsV1(digest, "src", "engine", "module", "dist", "packages")).toEqual(["src", "engine", "--component-module=module", "--distribution=dist", "--engine-packages=packages", `--component-source=${digest}`]);
});

test("publication requires the owned checkout source link before staging", () => {
  expect(() => rasterPreviewReadmeV1(false, "existing", "[source](https://example.test)")).toThrow();
  expect(rasterPreviewReadmeV1(false, "existing [source](https://example.test)\n", "[source](https://example.test)")).toBe("existing [source](https://example.test)\n");
  expect(rasterPreviewReadmeV1(true, "existing\n", "[source](https://example.test)")).toBe("existing\n\n[source](https://example.test)\n");
});

test("the release entrypoint checks both boundaries and never writes checkout README", () => {
  const stage = readFileSync(new URL("./stage-raster-pages.ts", import.meta.url), "utf8");
  const input = stage.indexOf("assertRasterEngineEvidenceV1(false, materials.engineAssets, await readRasterEngineAssetsV1(resolve(distribution), signal))");
  const packed = stage.indexOf("assertRasterEngineEvidenceV1(false, materials.engineAssets, await readRasterEngineAssetsV1(candidate, signal))");
  expect(input).toBeGreaterThan(0);
  expect(input).toBeLessThan(stage.indexOf("await packStaticSite("));
  expect(packed).toBeGreaterThan(stage.indexOf("await packStaticSite("));
  expect(packed).toBeLessThan(stage.indexOf("await completeRasterStage("));
  expect(stage).toContain("browser: (engine) => verifyRasterSmoke(proof, signal, engine)");
  expect(stage).toContain('sourceArtifactOwner: proofOnly ? undefined : "os-dev:local-site:raster:react"');
  expect(stage).not.toContain("appendFile(readmePath");
  const chain = readFileSync(new URL("./release-chain.ts", import.meta.url), "utf8");
  const release = chain.slice(chain.indexOf("  release: async () => {"));
  expect(release.indexOf("rasterReleaseInventoryArgsV1(")).toBeGreaterThan(0);
  expect(release.indexOf("raster-release-inventory.ts")).toBeLessThan(release.indexOf("staging(\"release\""));
});
