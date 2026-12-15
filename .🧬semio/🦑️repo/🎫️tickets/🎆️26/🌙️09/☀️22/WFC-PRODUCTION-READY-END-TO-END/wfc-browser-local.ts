import { traceCommitSource } from "./wfc-commit-trace.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import assert from "node:assert/strict";
import { constants, createReadStream, existsSync } from "node:fs";
import { copyFile, cp, mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { PLAYGROUND_ASSET_PROVIDERS_V1 } from "@semio-tech/plugin-registry/playground/assets/composition";
import { nextActivationReceipt, PLAYGROUND_SESSION_VITE_SPECIFIER, publishActivationReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import { activationFilesDigest } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts";
import { createFrameworkOsDevConfig } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts";
import { catalogBuildInventoryV1, readRequiredCatalogProjectionV1, requiredRuntimeCatalogProjectionRootV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import { MODULE_SHARD_DIRECTORY, moduleDirectoryName } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { renderPlaygroundSessionTypeScript } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🟦️.ts";
import { artifactFiles } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";
import { finalizePluginDescriptor } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🛂️descriptor/🟦️.ts";
import { rewritePreview2ShimImports, transpilePluginComponentModulesAsync } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🟦️.ts";
import { monolithicComponentTable, pluginComponentBridgeSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";
import { hostShimSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts";
import { PLUGIN_HOST_SHIM_FILE, SHARD_WORKER_FILE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts";
import { ensurePreview2ShimVendorAt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🩹️preview2-shim-patches/🟦️.ts";
import { shardWorkerSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";
import { FONT_ASSET, validateFontAsset } from "../../../../../../../🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/🟦️.ts";
import { componentFileSha256, exactComponentInput } from "../../../🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/exact-component-input.mjs";

const workspace = resolve(import.meta.dir, "../../../../../../..");
const stageName = process.env.WFC_BROWSER_STAGE ?? "wfc-browser";
assert.match(stageName, /^[a-z0-9-]+$/u);
const scratch = join(import.meta.dir, "🗑️generated", stageName);
const moduleRoot = join(scratch, "modules");
const catalogRoot = requiredRuntimeCatalogProjectionRootV1();
const projection = readRequiredCatalogProjectionV1(catalogRoot);
const inventory = catalogBuildInventoryV1(projection);
const variants = inventory.playgrounds.filter(row => row.pluginId === "wfc");
const component = inventory.plugins.find(row => row.pluginId === "wfc");
assert.ok(component && variants.length === 5, "The generated catalog must contain WFC and its five playgrounds");
const componentBase = component.packageName.replaceAll("-", "_");
const vendor = join(moduleRoot, PREVIEW2_VENDOR_RELATIVE);
const moduleName = moduleDirectoryName("wfc", inventory.moduleDirectories);
const moduleDirectory = join(moduleRoot, moduleName);
const activationRoot = (variant: string) => join(scratch, variant, "activation");
const sessionPath = (variant: string) => join(scratch, variant, "session.ts");
const extensionsRoot = join(scratch, "extensions");
const catalogOwner = join(workspace, "✏️s", "🧑‍💻dev", "🧩️catalog", "🟦️.ts").replaceAll("\\", "/");
const formatOwner = join(workspace, "✏️s", "🧑‍💻dev", "🚀️entry", "🧭️format-catalog", "🟦️.ts").replaceAll("\\", "/");
const formatClaims = resolve(catalogRoot, "../stdio-format-claims.json").replaceAll("\\", "/");
const publishedCatalogSources = new Map(["🧩️plugins/🟦️.ts", "🎮️playgrounds/🟦️.ts"].map(path => ["./🤖️generated/" + path, join(catalogRoot, path).replaceAll("\\", "/")]));
const ticketFont = {
  name: "wfc-local-font",
  enforce: "pre" as const,
  configureServer(server: import("vite").ViteDevServer) {
    server.middlewares.use((request, response, next) => {
      if (decodeURI((request.url ?? "").split("?")[0]!) !== "/🔌️plugin-modules/🪞️vendor/" + FONT_ASSET) return next();
      const file = join(moduleRoot, "🪞️vendor", FONT_ASSET);
      if (!existsSync(file)) return next();
      response.setHeader("content-type", "application/octet-stream");
      if (request.method === "HEAD") return response.end();
      if (request.method !== "GET") return next();
      createReadStream(file).on("error", next).pipe(response);
    });
  },
};
/** 🩺️ Seed guest diagnostics before any application or shard worker starts. */
export function ticketDiagnosticsHtml(enabled: boolean) {
  return enabled ? [{ tag: "script", injectTo: "head-prepend" as const, children: 'try { localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"); } catch {}' }] : [];
}

export const ticketCatalog = {
  name: "wfc-local-catalog",
  enforce: "pre" as const,
  resolveId(id: string, importer?: string) {
    const owner = importer?.split("?")[0]?.replaceAll("\\", "/");
    if (owner === catalogOwner) return publishedCatalogSources.get(id);
    if (owner === formatOwner && id === "./🤖️generated/stdio-format-claims.json") return formatClaims;
  },
};

async function prepareSupport(fontPath?: string, fontHash?: string): Promise<void> {
  for (const path of [...publishedCatalogSources.values(), formatClaims]) assert.ok(await Bun.file(path).exists(), path);
  const shard = join(moduleRoot, MODULE_SHARD_DIRECTORY);
  await mkdir(shard, { recursive: true });
  await mkdir(extensionsRoot);
  ensurePreview2ShimVendorAt(vendor, workspace);
  if (fontPath !== undefined) {
    assert.match(fontHash ?? "", /^[a-f0-9]{64}$/u);
    const bytes = await readFile(fontPath);
    assert.ok(validateFontAsset(bytes) > 0);
    assert.equal(await componentFileSha256(fontPath), fontHash);
    await copyFile(fontPath, join(moduleRoot, "🪞️vendor", FONT_ASSET));
    assert.equal(await componentFileSha256(join(moduleRoot, "🪞️vendor", FONT_ASSET)), fontHash);
  }
  await writeFile(join(shard, SHARD_WORKER_FILE), shardWorkerSource());
  for (const { variant } of variants) {
    await mkdir(join(scratch, variant));
    await writeFile(sessionPath(variant), renderPlaygroundSessionTypeScript(variant, projection));
  }
}

async function stage(componentPath: string, componentHash: string, emitterPath: string, emitterHash: string, signal: AbortSignal, fontSha256?: string): Promise<void> {
  assert.match(componentHash ?? "", /^[a-f0-9]{64}$/u);
  assert.match(emitterHash ?? "", /^[a-f0-9]{64}$/u);
  const wasm = resolve(componentPath);
  const emitter = resolve(emitterPath);
  assert.equal(await componentFileSha256(wasm), componentHash);
  assert.equal(await componentFileSha256(emitter), emitterHash);
  const emittedDir = join(scratch, "descriptor");
  await mkdir(emittedDir);
  console.log("Describing the WFC component");
  const describe = Bun.spawn(["repo", "capacity", "run", "--memory=1536", "--", emitter, "describe", wasm, "--out", emittedDir], { stdout: "inherit", stderr: "inherit", signal });
  assert.equal(await describe.exited, 0, "The native emitter must describe the selected component");
  const emitted = await exactComponentInput(wasm, emittedDir);
  assert.equal(emitted.identity.component, componentHash);
  assert.equal(await componentFileSha256(emitter), emitterHash);
  const descriptor = finalizePluginDescriptor(emitted.pack, "wfc");
  const semantic = JSON.parse(descriptor.json);
  assert.deepEqual(semantic, JSON.parse(new TextDecoder().decode(emitted.json)));
  await mkdir(moduleDirectory);
  console.log("Materializing the WFC browser modules");
  await transpilePluginComponentModulesAsync(wasm, moduleDirectory, componentBase, { repoRoot: workspace, mode: "prototype", preview2VendorDir: vendor, signal });
  rewritePreview2ShimImports(join(moduleDirectory, componentBase + ".js"), vendor);
  await Promise.all([
    writeFile(join(moduleDirectory, "🛂️.descriptor.semio"), descriptor.pack),
    writeFile(join(moduleDirectory, "🔣️.json"), descriptor.json),
    writeFile(join(moduleDirectory, "🌉️bridge.js"), pluginComponentBridgeSource(componentBase, monolithicComponentTable(semantic, componentBase))),
    writeFile(join(moduleDirectory, PLUGIN_HOST_SHIM_FILE), hostShimSource()),
  ]);
  assert.equal(await componentFileSha256(wasm), componentHash, "Component changed while staging");
  const descriptorSha256 = await componentFileSha256(join(moduleDirectory, "🛂️.descriptor.semio"));
  assert.equal(descriptorSha256, emitted.identity.pack, "Staged descriptor differs from the native emission");
  const artifactSha256 = await activationFilesDigest(artifactFiles(moduleRoot));
  const evidence = { componentSha256: componentHash, descriptorSha256, artifactSha256, moduleName, componentBase, fontSha256 };
  for (const { variant } of variants) {
    signal.throwIfAborted();
    publishActivationReceipt(activationRoot(variant), nextActivationReceipt(variant, "prototype", [{ pluginId: "wfc", artifactSha256 }]));
  }
  signal.throwIfAborted();
  await writeFile(join(scratch, "component-materialization.json"), JSON.stringify(evidence));
  console.log(JSON.stringify(evidence));
}

if (import.meta.main) {
  const cancellation = new AbortController();
  process.once("SIGINT", () => cancellation.abort());
  process.once("SIGTERM", () => cancellation.abort());
  const [action, ...args] = process.argv.slice(2);
  assert.ok(action === "support" && args.length === 0 || action === "stage" && [4, 6].includes(args.length) || action === "support-receipts" && args.length === 3, "Use support, stage <component> <sha256> <emitter> <sha256> [<font> <sha256>], or support-receipts <source-stage> <font> <sha256>");
  await mkdir(join(import.meta.dir, "🗑️generated"), { recursive: true });
  await mkdir(scratch);
  if (action === "support-receipts") {
    assert.match(args[0]!, /^[a-z0-9-]+$/u);
    assert.notEqual(args[0], stageName);
    const source = join(import.meta.dir, "🗑️generated", args[0]!);
    await cp(join(source, "modules"), moduleRoot, { recursive: true, mode: constants.COPYFILE_FICLONE });
    await prepareSupport(resolve(args[1]!), args[2]);
    const artifactSha256 = await activationFilesDigest(artifactFiles(moduleRoot));
    for (const { variant } of variants) publishActivationReceipt(activationRoot(variant), nextActivationReceipt(variant, "prototype", [{ pluginId: "wfc", artifactSha256 }]));
    const evidence = JSON.parse(await readFile(join(source, "component-materialization.json"), "utf8"));
    await writeFile(join(scratch, "component-materialization.json"), JSON.stringify({ ...evidence, artifactSha256, fontSha256: args[2] }));
    console.log(JSON.stringify({ scratch, artifactSha256, fontSha256: args[2] }));
  } else {
    await prepareSupport(args[4], args[5]);
    if (action === "stage") await stage(args[0]!, args[1]!, args[2]!, args[3]!, cancellation.signal, args[5]);
    else console.log(JSON.stringify({ scratch, variants: variants.map(row => row.variant) }));
  }
}

const entry = join(workspace, "✏️s", "🧑‍💻dev", "🎭️variants", "🀄️wfc", "🚀️entry", "🟦️.ts").replaceAll("\\", "/");
export default async (inputs: { command: "serve" | "build"; mode: string }) => {
  const variant = process.env.SEMIO_PLUGIN ?? "";
  assert.ok(variants.some(row => row.variant === variant), "Select a WFC variant with SEMIO_PLUGIN");
  assert.equal(inputs.command, "serve");
  process.env.SEMIO_VITE_CACHE_DIRECTORY ??= join(repositoryCachePartitionRootDataV1(workspace, "products"), "vite", stageName, variant);
  const configure = createFrameworkOsDevConfig({
    inventory: { ...inventory, assetProviders: PLAYGROUND_ASSET_PROVIDERS_V1, browserHost: () => ({ moduleRoot, activationRoot: activationRoot(variant), extensionsRoot }) },
    brands: [],
    browserSessionFactories: [],
    browserEntry: "/@fs/" + entry,
  });
  const config = await configure(inputs);
  const aliases = config.resolve?.alias;
  assert.ok(Array.isArray(aliases));
  const catalogEntry = join(workspace, "✏️s", "🧑‍💻dev", "🧩️catalog", "📦️packages", "🟦️typescript", "🟦️.ts").replaceAll("\\", "/");
  return {
    ...config,
    cacheDir: join(scratch, variant, "vite"),
    plugins: [ticketFont, ticketCatalog, { name: "wfc-commit-trace", enforce: "pre" as const, transform: (code: string, id: string) => process.env.WFC_COMMIT_TRACE === "1" || process.env.WFC_CANVAS_WITNESS === "1" ? traceCommitSource(code, id, process.env.WFC_COMMIT_TRACE === "1") : code }, { name: "wfc-ticket-diagnostics", enforce: "pre" as const, transformIndexHtml: () => ticketDiagnosticsHtml(process.env.WFC_BROWSER_DIAGNOSTICS === "1") }, ...(config.plugins ?? [])],
    resolve: { ...config.resolve, alias: [{ find: PLAYGROUND_SESSION_VITE_SPECIFIER, replacement: sessionPath(variant) }, { find: /^@semio-tech\/s-dev-catalog-ts$/u, replacement: catalogEntry }, ...aliases] },
  };
};
