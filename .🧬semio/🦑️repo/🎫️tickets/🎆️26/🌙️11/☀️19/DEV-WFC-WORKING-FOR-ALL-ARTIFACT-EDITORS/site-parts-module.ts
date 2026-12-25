// Turns a built wfc component core into the browser module folder Vite copies, without the graph service: native transpile,
// bindings, the module's own describe(), the bridge and the markers. It refuses a core whose contract the TypeScript side
// does not admit. The receipt's source and provenance digests are zero: this module is bound to no compiler observation.
// Run: node <this file> <checkout> <core.wasm> <products root> <prototype|release> <native transpiler> <work folder>
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { cp, lstat, mkdir, readdir, rm, writeFile } from "node:fs/promises";
import { join, relative, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [checkout, core, products, mode, transpiler, work] = process.argv.slice(2).map((value, index) => (index === 3 ? value : resolve(value)));
const load = (path: string) => import(pathToFileURL(join(checkout!, "🧰️framework", path)).href);
const plugin = "🛍️products/💻️os/🔨️modules/🔌️plugin", bundle = `${plugin}/🌐️browser-bundle`, kernel = "🔨️modules/🎠️kernel";
const { transpilePluginComponentModulesAsync, rewritePreview2ShimImports } = await load(`${bundle}/🏗️materialization/🟦️.ts`);
const { hostShimSource } = await load(`${bundle}/🏗️materialization/🪢️host-shim-source/🟦️.ts`);
const { PLUGIN_HOST_SHIM_FILE } = await load(`${bundle}/🏗️materialization/🧾️contract/🟦️.ts`);
const { pluginComponentBridgeSource, monolithicComponentTable } = await load(`${bundle}/🏗️materialization/🌉️component-bridge-source/🟦️.ts`);
const { PLUGIN_DESCRIPTOR_PROBE_SOURCE, finalizePluginDescriptor } = await load(`${bundle}/🛂️descriptor/🟦️.ts`);
const { PREVIEW2_VENDOR_RELATIVE } = await load(`${bundle}/🕸️imports/🟦️.ts`);
const { MODULE_BRIDGE_FILE, componentModuleOwnerV1 } = await load(`${plugin}/📇️registry/📦️deployment/🟦️.ts`);
const { COMPONENT_RECEIPT_FILE, encodeComponentReceiptV1 } = await load(`${plugin}/📦️packages/🦀️rust/🖨️describe/🏷️component-receipt/🟦️.ts`);
const { fetchDescriptorManifest } = await load(`${kernel}/🛂️descriptor-admission/🟦️.ts`);
const { APP_CHANNEL_VERSION } = await load("🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts");

const base = "semio_hub_wfc_component", pluginId = "wfc";
const crate = "🌎️hub/🧩️compositions/🀄️wfc/🧩️component/📦️packages/🦀️rust";
const modules = join(products!, "browser", mode!, "modules"), vendor = join(modules, PREVIEW2_VENDOR_RELATIVE);
const transpiled = join(work!, "transpiled"), target = join(modules, "🀄️wfc");
const environment = { ...process.env, SEMIO_NATIVE_TRANSPILE_BIN: transpiler, SEMIO_BUILD_MODE: mode, SEMIO_WASM_OPT: "0" };

const digest = async (path: string): Promise<string> => {
  const hash = createHash("sha256");
  for await (const chunk of createReadStream(path)) hash.update(chunk as Buffer);
  return hash.digest("hex");
};
const walk = async (folder: string): Promise<string[]> =>
  (await Promise.all((await readdir(folder, { withFileTypes: true })).map(async (entry) => (entry.isDirectory() ? walk(join(folder, entry.name)) : [join(folder, entry.name)])))).flat();

await rm(transpiled, { recursive: true, force: true });
await mkdir(transpiled, { recursive: true });
console.log("module: transpiling");
await transpilePluginComponentModulesAsync(core, transpiled, base, { repoRoot: checkout, mode, environment, preview2VendorDir: vendor });
await rm(target, { recursive: true, force: true });
await mkdir(modules, { recursive: true });
await cp(transpiled, target, { recursive: true });
await rm(transpiled, { recursive: true });
await writeFile(join(target, PLUGIN_HOST_SHIM_FILE), hostShimSource());
rewritePreview2ShimImports(join(target, `${base}.js`), vendor);

console.log("module: asking the component to describe itself");
const probe = spawnSync(process.execPath, ["--experimental-wasm-jspi", "--input-type=module", "--eval", PLUGIN_DESCRIPTOR_PROBE_SOURCE, join(target, `${base}.js`)], { cwd: checkout, encoding: "utf8", maxBuffer: 32 * 1024 * 1024 });
if (probe.status !== 0) throw new Error(`The core does not answer describe() under these bindings: ${probe.stderr.slice(-4000)}`);
const semantic = Buffer.from(probe.stdout.trim(), "base64");
const descriptor = finalizePluginDescriptor(semantic, pluginId);
const parsed = JSON.parse(descriptor.json);
const channel = parsed.executionProtocol?.appChannelVersion;
if (channel !== APP_CHANNEL_VERSION) throw new Error(`The core speaks app channel ${channel}, the TypeScript side ${APP_CHANNEL_VERSION}: build the core from the same sources`);
globalThis.fetch = (async () => new Response(descriptor.json, { headers: { "content-type": "application/json" } })) as typeof fetch;
await fetchDescriptorManifest(pluginId, "https://site.invalid/module/bridge.js");

await writeFile(join(target, "🔣️.json"), descriptor.json);
await writeFile(join(target, "🛂️.descriptor.semio"), descriptor.pack);
await writeFile(join(target, MODULE_BRIDGE_FILE), pluginComponentBridgeSource(base, monolithicComponentTable(parsed, base)));
const version = spawnSync("rustc", ["-vV"], { cwd: checkout, encoding: "utf8" }).stdout ?? "";
const rustc = `rustc ${/^release: (.+)$/mu.exec(version)?.[1]} (${/^commit-hash: (.+)$/mu.exec(version)?.[1]})`;
await writeFile(join(target, COMPONENT_RECEIPT_FILE), encodeComponentReceiptV1({ schema: "semio.plugin.component-receipt/v1", pluginId, packageId: "semio:wfc", profile: mode === "release" ? "release" : "prototype", target: "wasm32-wasip2", wasmSha256: await digest(core!), wasmBytes: (await lstat(core!)).size, semanticDescriptorSha256: createHash("sha256").update(semantic).digest("hex"), toolchain: rustc, sourceTreeDigest: "0".repeat(64), provenanceSha256: "0".repeat(64) }));
const files = (await walk(target)).map((path) => relative(target, path).replaceAll("\\", "/")).sort();
await writeFile(join(target, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: componentModuleOwnerV1(crate), files }));
console.log(`module: ${files.length} files in ${target}`);
