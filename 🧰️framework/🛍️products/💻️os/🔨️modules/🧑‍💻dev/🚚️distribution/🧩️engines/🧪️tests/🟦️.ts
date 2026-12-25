import { expect, test } from "bun:test";
import { relative } from "node:path";
import { distributionChunkName, distributionLayoutForModeV1 } from "../../🟦️.ts";
import { frameworkOsViteArtifactPathsV1 } from "../../../🏗️builder/🌐️vite/📥️artifacts/🟦️.ts";
import { frameworkOsEngineDeliveriesV1 } from "../../../🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import { distributionArtifactInputsV1, distributionEngineModulesV1 } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

test("a distribution build requests exactly the engines it ships", () => {
  const root = "/products", paths = frameworkOsViteArtifactPathsV1(root, "release");
  const engines = frameworkOsEngineDeliveriesV1(root, { version: 1, mode: "release", facet: "distribution" });
  for (const row of fixture.builds) {
    const requested = distributionArtifactInputsV1(root, "release", row.environment).map(input => input.path);
    expect(engines.filter(engine => requested.includes(engine.request.path)).map(engine => engine.id), row.id).toEqual(row.engines);
    expect(requested.includes(paths.flow), row.id).toBe(row.flow);
    expect(requested, row.id).toContain(paths.fonts);
  }
});

test("every engine package, shipped or stubbed, stands where the bundle layout names a chunk", () => {
  const workspace = "/workspace", products = "/workspace/.cache/products", layout = distributionLayoutForModeV1(workspace, products, "release");
  const modules = Object.values(distributionEngineModulesV1(products, "release"));
  expect(modules.length).toBe(6);
  for (const module of modules) expect(distributionChunkName(layout, { facadeModuleId: relative(workspace, module).replaceAll("\\", "/"), moduleIds: [] })).toStartWith(layout.bundles + "/");
});
