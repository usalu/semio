import assert from "node:assert/strict";
import { copyFile, mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { specificOsDevBuildInventoryV1 } from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/🏗️builder/🟦️.ts";
import { builtPluginModulesRootIn, nextActivationReceipt, PLAYGROUND_SESSION_VITE_SPECIFIER, publishActivationReceipt, readActivationReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import { createFrameworkOsDevConfig } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts";
import { readGeneratedCatalogProjection } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import { MODULE_SHARD_DIRECTORY, moduleDirectoryName } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { renderPlaygroundSessionTypeScript } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🟦️.ts";
import { activationFilesDigest } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts";
import { artifactFiles } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";
import { finalizePluginDescriptor } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🛂️descriptor/🟦️.ts";
import { rewritePreview2ShimImports, transpilePluginComponentModulesAsync } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🟦️.ts";
import { monolithicComponentTable, pluginComponentBridgeSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";
import { hostShimSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts";
import { SHARD_WORKER_FILE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts";
import { ensurePreview2ShimVendorAt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🩹️preview2-shim-patches/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { componentFileSha256, readVerifiedComponentInput } from "./exact-component-input.mjs";

const workspace = resolve(import.meta.dir, "../../../../../../..");
const preview = process.env.WFC_PREVIEW_DIRECTORY ?? "wfc-preview";
if (!/^[a-z0-9-]+$/u.test(preview)) throw new Error("Provide a preview directory name");
const scratch = join(import.meta.dir, "🗑️generated", preview);
const moduleStage = process.env.WFC_PREVIEW_MODULE_STAGE ?? preview;
assert.match(moduleStage, /^[a-z0-9-]+$/u);
const modules = join(import.meta.dir, "🗑️generated", moduleStage);
const roots = {
  moduleRoot: join(modules, "modules"),
  activationRoot: join(scratch, "activation"),
  extensionsRoot: join(scratch, "extensions"),
};
const variant = process.env.WFC_PREVIEW_VARIANT ?? "wfc3d";
if (!["bitmap", "grid2d", "wfc2d", "grid3d", "wfc3d"].includes(variant)) throw new Error("Provide an authored WFC playground variant");
const inventory = specificOsDevBuildInventoryV1();
const component = "semio_hub_wfc_component";
const session = join(scratch, "session.ts").replaceAll("\\", "/");
const entry = join(workspace, "✏️s", "🧑‍💻dev", "🎭️variants", "🀄️wfc", "🚀️entry", "🟦️.ts").replaceAll("\\", "/");

if (import.meta.main && moduleStage !== preview) {
  const [componentPath, expectedSha, expectedStage] = process.argv.slice(2);
  assert.match(expectedSha, /^[a-f0-9]{64}$/u);
  assert.match(expectedStage, /^[a-f0-9]{64}$/u);
  assert.equal(await componentFileSha256(resolve(componentPath)), expectedSha);
  const old = readActivationReceipt(join(modules, "activation"));
  assert.equal(old.profile, "prototype");
  assert.deepEqual(old.plugins.map(plugin=>plugin.pluginId), ["wfc"]);
  const artifactSha256 = await activationFilesDigest(artifactFiles(roots.moduleRoot));
  assert.equal(artifactSha256, expectedStage);
  assert.equal(old.plugins[0]!.artifactSha256, artifactSha256);
  const base = JSON.parse(await readFile(join(modules, "component-materialization.json"), "utf8"));
  const descriptorSha256 = await componentFileSha256(join(roots.moduleRoot, moduleDirectoryName("wfc", inventory.moduleDirectories), "🛂️.descriptor.semio"));
  assert.deepEqual(base, { componentSha256: expectedSha, descriptorSha256, artifactSha256 });
  await mkdir(scratch);
  await mkdir(roots.extensionsRoot);
  await writeFile(session, renderPlaygroundSessionTypeScript(variant, readGeneratedCatalogProjection(join(workspace, "✏️s", "🧑‍💻dev", "🧩️catalog", "🤖️generated"))));
  await writeFile(join(scratch, "component-materialization.json"), JSON.stringify(base));
  publishActivationReceipt(roots.activationRoot, nextActivationReceipt(variant, "prototype", [{ pluginId: "wfc", artifactSha256 }]));
  console.log(JSON.stringify({variant, moduleStage, ...base}));
} else if (import.meta.main) {
  const [componentPath, descriptorName] = process.argv.slice(2);
  assert.ok(componentPath, "Provide the compiled WFC component path");
  assert.ok(descriptorName, "Provide the component-emitted descriptor directory");
  assert.match(descriptorName, /^[a-z0-9-]+$/u);
  const wasm = resolve(componentPath);
  const descriptorDirectory = join(import.meta.dir, "🗑️generated", descriptorName);
  const emitted = await readVerifiedComponentInput(wasm, descriptorDirectory);
  const descriptor = finalizePluginDescriptor(emitted.pack, "wfc");
  const semantic = JSON.parse(descriptor.json);
  assert.deepEqual(semantic, JSON.parse(new TextDecoder().decode(emitted.json)));
  const module = join(roots.moduleRoot, moduleDirectoryName("wfc", inventory.moduleDirectories));
  const vendor = join(roots.moduleRoot, PREVIEW2_VENDOR_RELATIVE);
  await mkdir(scratch);
  await mkdir(roots.extensionsRoot);
  await mkdir(module, { recursive: true });
  await transpilePluginComponentModulesAsync(wasm, module, component, { repoRoot: workspace, mode: "prototype", preview2VendorDir: vendor });
  rewritePreview2ShimImports(join(module, component + ".js"), vendor);
  await Promise.all([
    writeFile(join(module, "🛂️.descriptor.semio"), descriptor.pack),
    writeFile(join(module, "🔣️.json"), descriptor.json),
    writeFile(join(module, "🌉️bridge.js"), pluginComponentBridgeSource(component, monolithicComponentTable(semantic, component))),
    writeFile(join(module, "🟨️.js"), hostShimSource()),
    writeFile(session, renderPlaygroundSessionTypeScript(variant, readGeneratedCatalogProjection(join(workspace, "✏️s", "🧑‍💻dev", "🧩️catalog", "🤖️generated")))),
  ]);
  ensurePreview2ShimVendorAt(vendor, workspace);
  const shard = join(roots.moduleRoot, MODULE_SHARD_DIRECTORY);
  await mkdir(shard, { recursive: true });
  await copyFile(join(builtPluginModulesRootIn(workspace, "prototype"), MODULE_SHARD_DIRECTORY, SHARD_WORKER_FILE), join(shard, SHARD_WORKER_FILE));
  const artifactSha256 = await activationFilesDigest(artifactFiles(roots.moduleRoot));
  const componentSha256 = await componentFileSha256(wasm);
  const descriptorSha256 = await componentFileSha256(join(module, "🛂️.descriptor.semio"));
  assert.equal(componentSha256, emitted.identity.component, "WFC component changed while staging");
  assert.equal(descriptorSha256, emitted.identity.pack, "Canonical WFC descriptor differs from the emitted Pack");
  const materialized = { componentSha256, descriptorSha256, artifactSha256 };
  await Bun.write(join(scratch, "component-materialization.json"), JSON.stringify(materialized));
  publishActivationReceipt(roots.activationRoot, nextActivationReceipt(variant, "prototype", [{ pluginId: "wfc", artifactSha256 }]));
  console.log(JSON.stringify(materialized));
}

const configure = createFrameworkOsDevConfig({
  inventory: { ...inventory, browserHost: () => roots },
  brands: [],
  browserSessionFactories: [],
  browserEntry: "/@fs/" + entry,
});
export default async (inputs: Parameters<typeof configure>[0]) => {
  process.env.SEMIO_VITE_CACHE_DIRECTORY ??= join(repositoryCachePartitionRootDataV1(workspace, "products"), preview + "-vite");
  const config = await configure(inputs);
  const aliases = config.resolve?.alias;
  if (!Array.isArray(aliases)) throw new Error("Expected an explicit session alias list");
  return {
    ...config,
    resolve: { ...config.resolve, alias: [{ find: PLAYGROUND_SESSION_VITE_SPECIFIER, replacement: session }, ...aliases] },
  };
};
