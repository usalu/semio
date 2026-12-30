import { expect, test } from "bun:test";
import { createRequire } from "node:module";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import fixture from "./inference-bim-fixture.json";

const base = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference");
const require = createRequire(join(base, "🧪️tests/💾️cache/🟦️.ts"));
const plugin = await import(join(base, "🟨️.mjs"));
await plugin.libraryBootstrap;
const { parseCatalogBuildContributionV1 } = require("@semio-tech/plugin-registry-publication/build");
const { frameworkOsEngineSourceOwnersV1 } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts"));
const nodes = await import(join(base, "📦️project-nodes/🟨️.mjs"));

test("held fixture selects the BIM release producer with its prerequisites", async () => {
  const generated = resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "inference-"));
  const put = async (path: string, text: string) => { await mkdir(dirname(join(root, path)), { recursive: true }); await writeFile(join(root, path), text); };
  const toml = require("@iarna/toml");
  try {
    await put("Cargo.toml", "[workspace]\nmembers=['components/a','components/b']\nresolver='2'\n");
    const wgpu = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🟦️typescript";
    const flow = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🎁️browser-package/📦️packages/🦀️rust";
    await put(wgpu + "/📋️project.json", JSON.stringify({ name: "renderer", targets: { wasm: { configurations: { prototype: { env: { SEMIO_BUILD_MODE: "prototype" } }, release: { env: { SEMIO_BUILD_MODE: "release" } } } } } }));
    await put(flow + "/📋️project.json", JSON.stringify({ name: "flow", targets: { wasm: {} } }));
    for (const [index, owner] of frameworkOsEngineSourceOwnersV1("distribution").entries()) await put(owner + "/📋️project.json", JSON.stringify({ name: "engine" + index, targets: { wasm: {} } }));
    for (const [id, dependencies] of [["a", ["b"]], ["b", []]] as const) {
      const manifest = { package: { name: id, version: "0.0.0", metadata: { component: { package: "semio:" + id }, semio: { "component-kind": "plugin", "depends-on": dependencies, playground: id === "a" ? [{ variant: "bim", ports: { wgpu: 12345 } }, { variant: "other", ports: { wgpu: 12346 } }] : [] } } }, dependencies: Object.fromEntries(dependencies.map(dep => [dep, { path: "../" + dep }])) };
      await put(`components/${id}/Cargo.toml`, toml.stringify(manifest));
    }
    const publication = { version: 1, ownerRoot: "catalog/publication", outputRoot: "catalog/publication/output", contributions: [{ ownerRoot: "components", packageRoots: ["components"] }] };
    const contributions = [parseCatalogBuildContributionV1({ version: 1, publication, projectRoot: "catalog", project: "catalog", generateTarget: "generate", inputs: [] })];
    const selected = nodes.playgroundPreparationSelectionV1({ targets: { [fixture.owner]: [fixture.target] } }, fixture.owner);
    expect(selected).toEqual([fixture.target]);
    const result = await plugin.cacheInternals.playgroundPreparationTargets(["components/a/Cargo.toml", "components/b/Cargo.toml"], root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript", { generator: { ownership: "owned", target: "codegen:build", nativeConsumers: ["components/b"] } }, contributions, { workspaceRoot: root, preparationControl: { advance: async () => {} } }, selected);
    const target = result[fixture.target];
    expect(target).toBeDefined();
    expect(result["build-other-react-release"]).toBeUndefined();
    expect(target.options.command).toBe(fixture.command);
    expect(target.outputs).toEqual([fixture.output]);
    expect(target.dependsOn).toEqual(fixture.dependencies);
    expect(target.inputs).toContainEqual({ env: "S_HUB_URL" });
    expect(target.inputs).toContainEqual({ env: "S_DATA_DIR" });
    expect(target.cache).toBe(true);
  } finally { await rm(root, { recursive: true, force: true }); }
}, 30000);
