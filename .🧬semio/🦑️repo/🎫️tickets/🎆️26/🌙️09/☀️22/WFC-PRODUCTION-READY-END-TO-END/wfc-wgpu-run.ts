import { createServer } from "vite";
import { issueRepositoryScriptProvidersV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts";
import { pathToFileURL } from "node:url";
import { createWgpuBrowserConfig } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🟦️.ts";
import { readNativeCatalogV1 } from "@semio-tech/plugin-registry/runtime";
import { resolveAssetDeliveryModeV1 } from "@semio-tech/assets/resolver/dispatch";
import { assertWfcMaterializedComponent, verifyWfcComponentReceipt } from "./wfc-component-receipt.ts";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readdir } from "node:fs/promises";
import { join, resolve } from "node:path";
import { readActivationReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import { activationFilesDigest } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts";
import { artifactFiles } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { runProbe } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧪️time-travel/🎪️run/🟦️.ts";
import { configure } from "@semio-tech/framework-time-travel-ts/testing/arguments";
import { timeTravelScenarioV1 } from "./wfc-wgpu-smoke.ts";
import { componentFileSha256 } from "../../../🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/exact-component-input.mjs";

const cancel = new AbortController();
process.once("SIGINT", () => cancel.abort());
process.once("SIGTERM", () => cancel.abort());
const origin = process.env.WFC_WGPU_SERVE;
let url: URL;
if (origin) {
  url = new URL(origin);
  assert.ok(url.protocol === "http:" && (url.hostname === "127.0.0.1" || url.hostname === "localhost"), "Use a local WGPU serve");
}
const generated = join(import.meta.dir, "🗑️generated");
const stageName = process.env.WFC_BROWSER_STAGE;
assert.ok(stageName && /^wfc-browser-r[1-9]\d*-wgpu$/u.test(stageName), "Select a receipt-backed WGPU browser stage");
const revision = stageName.slice("wfc-browser-".length, -"-wgpu".length);
const stage = join(generated, stageName);
const verified = await verifyWfcComponentReceipt(generated, revision);
const materialized = await Bun.file(join(stage, "component-materialization.json")).json();
assertWfcMaterializedComponent(materialized.componentSha256, verified.artifact.sha256);
const modules = join(stage, "modules");
assert.equal(await activationFilesDigest(artifactFiles(modules)), materialized.artifactSha256);
const activation = readActivationReceipt(join(stage, "wfc3d", "activation"));
assert.equal(activation.variant, "wfc3d");
assert.deepEqual(activation.plugins.map(plugin => [plugin.pluginId, plugin.artifactSha256]), [["wfc", materialized.artifactSha256]]);
assert.match(materialized.moduleName, /^(?!\.\.?$)[^/\\]+$/u);
assert.match(materialized.componentBase, /^[a-z0-9_]+$/u);
const directory = join(modules, materialized.moduleName);
const receiptSha256 = await componentFileSha256(join(directory, "🧾️receipt.json"));
assert.equal(receiptSha256, "73a316ff52570677ffed165f606568d4d1a4acb18197da73a3b8b9822c2c3ec6");
const prefix = materialized.componentBase + ".core";
const files = (await readdir(directory)).filter(name => name.startsWith(prefix) && /^\d*\.wasm$/u.test(name.slice(prefix.length))).sort();
assert.ok(files.includes(prefix + ".wasm"));
const cores = [];
for (const name of files) {
  cancel.signal.throwIfAborted();
  cores.push({ name, hash: await componentFileSha256(join(directory, name)) });
}
const runtimeProofPath = process.env.WFC_WGPU_RUNTIME_PROOF;
assert.ok(runtimeProofPath, "WFC_WGPU_RUNTIME_PROOF must name the verified renderer and worker hash evidence");
const runtime = await Bun.file(runtimeProofPath).json();
const runtimeFiles = [
  { path: "/🚀️boot.js/🟨️.js", hash: runtime.browserBootSha256, type: /^(?:application|text)\/javascript\b/u },
  { path: "/🎬️renderer-boot.js/🟨️.js", hash: runtime.rendererBootSha256, type: /^(?:application|text)\/javascript\b/u },
  { path: "/renderer-modules/wgpu/semio-renderer-wgpu-component_bg.wasm", hash: runtime.rendererWasmSha256, type: /^application\/wasm\b/u },
  { path: "/renderer-modules/wgpu/semio-renderer-wgpu-component.js", hash: runtime.rendererGlueSha256, type: /^(?:application|text)\/javascript\b/u },
  { path: "/🎞️frame-worker.js/🟨️.js", hash: runtime.workerSha256, type: /^(?:application|text)\/javascript\b/u },
];
async function verifyServedFile(path: string, expected: string, type: RegExp) {
  assert.match(expected ?? "", /^[a-f0-9]{64}$/u, path);
  const response = await fetch(new URL(path, url), { signal: AbortSignal.any([cancel.signal, AbortSignal.timeout(90000)]) });
  assert.equal(response.status, 200, path);
  assert.match(response.headers.get("content-type") ?? "", type, path);
  const hash = createHash("sha256");
  assert.ok(response.body, path);
  for await (const chunk of response.body) hash.update(chunk);
  assert.equal(hash.digest("hex"), expected, path);
}
async function verifyServe() {
  for (const file of runtimeFiles) await verifyServedFile(file.path, file.hash, file.type);
  await verifyServedFile("/🔌️plugin-modules/" + encodeURIComponent(materialized.moduleName) + "/🧾️receipt.json", receiptSha256, /^application\/json\b/u);
  for (const core of cores) await verifyServedFile("/🔌️plugin-modules/" + encodeURIComponent(materialized.moduleName) + "/" + core.name, core.hash, /^application\/wasm\b/u);
}
let server: Awaited<ReturnType<typeof createServer>> | undefined;
try {
  if (!origin) {
    const workspace = resolve(import.meta.dir, "../../../../../../..");
    const renderer = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu");
    Object.assign(process.env, { SEMIO_BUILD_MODE: "prototype", SEMIO_PLUGIN: "wfc3d", VITE_SEMIO_PLUGIN: "wfc3d", SEMIO_RENDERER: "wgpu", VITE_SEMIO_RENDERER: "wgpu", SEMIO_VITE_HMR: "0" });
    process.env.SEMIO_PLUGIN_CATALOG = join(stage, "catalog");
    const { ticketCatalog } = await import("./wfc-browser-local.ts");
    const plugins = await import(pathToFileURL(join(stage, "catalog/🧩️plugins/🟦️.ts")).href);
    const playgrounds = await import(pathToFileURL(join(stage, "catalog/🎮️playgrounds/🟦️.ts")).href);
    const playground = playgrounds.PLAYGROUND_BUILD_TARGETS.find((row: any) => row.variant === "wfc3d");
    assert.ok(playground, "The staged catalog must contain wfc3d");
    const targets = [...plugins.PLUGIN_BUILD_TARGETS, ...plugins.EXTENSION_TARGETS].map((row: any) => ({ pluginId: row.pluginId, wasmOut: row.wasmOut, role: row.role, capabilities: row.capabilities, ...(row.role === "extension" ? { extends: row.extends } : {}), contributes: row.contributes, consumes: row.consumes, dependsOn: row.dependsOn, activationEvents: row.activationEvents, moduleUrl: row.role === "extension" ? plugins.extensionModuleUrl(row.pluginId) : plugins.pluginModuleUrl(row.pluginId) }));
    const installed = new Set(targets.map((row: any) => row.pluginId));
    const catalog = { version: 1 as const, targets, hosts: plugins.PLUGIN_HOST_CONFIGS.map((row: any) => ({ pluginId: row.pluginId, landingAppId: row.landingAppId, hostAppId: row.hostAppId })), playgrounds: playgrounds.PLAYGROUND_BUILD_TARGETS.filter((row: any) => installed.has(row.pluginId)).map((row: any) => ({ variant: row.variant, pluginId: row.pluginId, aliases: row.aliases, ...(row.app === undefined ? {} : { app: row.app }) })) };
    const nativeCatalog = readNativeCatalogV1(await Bun.file(join(stage, "catalog/🦀️catalog.json")).json());
    issueRepositoryScriptProvidersV1(process.env);
    const config = createWgpuBrowserConfig({ workspace, root: join(renderer, "🌐️server"), profile: "prototype", variant: "wfc3d", catalog, nativeCatalog, compilerRoot: runtime.outputDirectory, moduleRoot: modules, capturedFontsRoot: join(modules, "🪞️vendor"), extensionRoot: join(stage, "extensions"), bootRoot: join(renderer, "🚀️browser-boot/🤖️generated"), libraryRoot: join(renderer, "🎬️renderer-boot/🤖️generated"), workerRoot: join(renderer, "🎞️frame-worker/🤖️generated"), reloadFile: join(stage, "wfc3d/activation/🔣️receipt.json"), assets: playground.assets, assetServeMode: resolveAssetDeliveryModeV1(process.env.SEMIO_ASSET_SERVE_MODE) });
    server = await createServer({ ...config, configFile: false, plugins: [ticketCatalog, ...(config.plugins ?? [])], server: { ...config.server, host: "127.0.0.1", port: 0, strictPort: false } });
    await server.listen();
    const address = server.httpServer?.address();
    assert.ok(address && typeof address !== "string", "WGPU server must bind a TCP port");
    url = new URL(`http://127.0.0.1:${address.port}/`);
    for (const target of targets) target.moduleUrl = new URL(target.moduleUrl, url).href;
    const entry = await fetch(url, { signal: AbortSignal.any([cancel.signal, AbortSignal.timeout(30000)]) });
    assert.equal(entry.status, 200, "WGPU server entry");
    const html = await entry.text();
    assert.ok(html.includes(`http://127.0.0.1:${address.port}/`), "Served catalog must use the actual listener port");
  }
  await verifyServe();
  configure(["--universal", "--serve", url.href, "--renderer", "wgpu", "--locales", "en,de", "--only", "104,9"], join(stage, "wfc3d", "wgpu-evidence"), cancel.signal, timeTravelScenarioV1);
const result = await runProbe(resolve(import.meta.dir, "../../../../../../.."));
await verifyServe();
assertWfcMaterializedComponent(materialized.componentSha256, (await verifyWfcComponentReceipt(generated, revision)).artifact.sha256);
console.log(JSON.stringify({ revision, componentSha256: verified.artifact.sha256, runtimeFiles, result }));
assert.ok(result.verdicts > 0 && result.failed === 0 && result.uncaught === 0 && result.hard === 0);
} finally {
  server?.httpServer?.closeAllConnections();
  await server?.close();
}
