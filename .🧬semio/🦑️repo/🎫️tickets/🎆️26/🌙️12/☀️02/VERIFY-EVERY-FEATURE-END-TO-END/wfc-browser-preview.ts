import { createHash } from "node:crypto";
import { copyFile, mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { specificOsDevBuildInventoryV1 } from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/🏗️builder/🟦️.ts";
import { builtPluginModulesRootIn, nextActivationReceipt, PLAYGROUND_SESSION_VITE_SPECIFIER, publishActivationReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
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

const workspace = resolve(import.meta.dir, "../../../../../../..");
const preview = process.env.WFC_PREVIEW_DIRECTORY ?? "wfc-preview";
if (!/^[a-z0-9-]+$/u.test(preview)) throw new Error("Provide a preview directory name");
const scratch = join(import.meta.dir, "🗑️generated", preview);
const roots = {
  moduleRoot: join(scratch, "modules"),
  activationRoot: join(scratch, "activation"),
  extensionsRoot: join(scratch, "extensions"),
};
const variant = "wfc3d";
const inventory = specificOsDevBuildInventoryV1();
const component = "semio_hub_wfc_component";
const session = join(scratch, "session.ts").replaceAll("\\", "/");
const entry = join(workspace, "✏️s", "🧑‍💻dev", "🎭️variants", "🀄️wfc", "🚀️entry", "🟦️.ts").replaceAll("\\", "/");

if (import.meta.main) {
  if (process.argv.length < 3 || process.argv.length > 4 || (process.argv[3] && process.argv[3] !== "--refresh-support")) {
    throw new Error("Provide the compiled WFC component path and optional --refresh-support");
  }
  const wasm = resolve(process.argv[2]!);
  const module = join(roots.moduleRoot, moduleDirectoryName("wfc", inventory.moduleDirectories));
  const vendor = join(roots.moduleRoot, PREVIEW2_VENDOR_RELATIVE);
  if (process.argv[3] !== "--refresh-support") {
    const descriptor = finalizePluginDescriptor(await readFile(join(workspace, "🌎️hub", "🧩️compositions", "🀄️wfc", "🧩️component", "🛂️.descriptor.semio")), "wfc");
    await mkdir(roots.extensionsRoot, { recursive: true });
    await mkdir(roots.moduleRoot, { recursive: true });
    await mkdir(module);
    await transpilePluginComponentModulesAsync(wasm, module, component, { repoRoot: workspace, mode: "prototype", preview2VendorDir: vendor });
    rewritePreview2ShimImports(join(module, component + ".js"), vendor);
    await Promise.all([
      writeFile(join(module, "🛂️.descriptor.semio"), descriptor.pack),
      writeFile(join(module, "🔣️.json"), descriptor.json),
      writeFile(join(module, "🌉️bridge.js"), pluginComponentBridgeSource(component, monolithicComponentTable(JSON.parse(descriptor.json), component))),
      writeFile(join(module, "🟨️.js"), hostShimSource()),
      writeFile(session, renderPlaygroundSessionTypeScript(variant, readGeneratedCatalogProjection(join(workspace, "✏️s", "🧑‍💻dev", "🧩️catalog", "🤖️generated")))),
    ]);
  } else if (!(await Bun.file(join(module, component + ".js")).exists())) {
    throw new Error("The WFC component must be staged before refreshing browser support");
  }
  ensurePreview2ShimVendorAt(vendor, workspace);
  const shard = join(roots.moduleRoot, MODULE_SHARD_DIRECTORY);
  await mkdir(shard, { recursive: true });
  await copyFile(join(builtPluginModulesRootIn(workspace, "prototype"), MODULE_SHARD_DIRECTORY, SHARD_WORKER_FILE), join(shard, SHARD_WORKER_FILE));
  const artifactSha256 = await activationFilesDigest(artifactFiles(roots.moduleRoot));
  publishActivationReceipt(roots.activationRoot, nextActivationReceipt(variant, "prototype", [{ pluginId: "wfc", artifactSha256 }]));
  const hash = createHash("sha256");
  for await (const chunk of Bun.file(wasm).stream()) hash.update(chunk);
  console.log(JSON.stringify({ componentSha256: hash.digest("hex"), artifactSha256 }));
}

const configure = createFrameworkOsDevConfig({
  inventory: { ...inventory, browserHost: () => roots },
  brands: [],
  browserSessionFactories: [],
  browserEntry: "/@fs/" + entry,
});
export default async (inputs: Parameters<typeof configure>[0]) => {
  const config = await configure(inputs);
  const aliases = config.resolve?.alias;
  if (!Array.isArray(aliases)) throw new Error("Expected an explicit session alias list");
  return {
    ...config,
    resolve: { ...config.resolve, alias: [{ find: PLAYGROUND_SESSION_VITE_SPECIFIER, replacement: session }, ...aliases] },
  };
};
