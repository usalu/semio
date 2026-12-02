/** 🧪️ Exercises the fallback browser materializer without changing the preview cache. */
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = resolve(import.meta.dir, "../../../../../../..");
const framework = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle");
const materialization = join(framework, "🏗️materialization");
const { transpilePluginComponentModulesAsync, rewritePreview2ShimImports } = await import(pathToFileURL(join(materialization, "🟦️.ts")).href);
const { ensurePreview2ShimVendorAt } = await import(pathToFileURL(join(materialization, "🩹️preview2-shim-patches/🟦️.ts")).href);
const { hostShimSource } = await import(pathToFileURL(join(materialization, "🪢️host-shim-source/🟦️.ts")).href);
const { PLUGIN_HOST_SHIM_FILE } = await import(pathToFileURL(join(materialization, "🧾️contract/🟦️.ts")).href);
const { PLUGIN_DESCRIPTOR_PROBE_SOURCE, finalizePluginDescriptor } = await import(pathToFileURL(join(framework, "🛂️descriptor/🟦️.ts")).href);
const base = "semio_s_plugin_process_robotic_component";
const generated = join(import.meta.dir, "🗑️generated");
const wasm = join(generated, "native/target/wasm32-wasip2/wasm-prototype", `${base}.wasm`);
const modulePath = join(generated, "robotic-materializer-probe/module");
const vendorPath = join(generated, "robotic-materializer-probe/vendor");
mkdirSync(modulePath, { recursive: true });
ensurePreview2ShimVendorAt(vendorPath, root);
await transpilePluginComponentModulesAsync(wasm, modulePath, base, { repoRoot: root, mode: "prototype", preview2VendorDir: vendorPath, environment: process.env });

const entry = join(modulePath, `${base}.js`);
rewritePreview2ShimImports(entry, vendorPath);
writeFileSync(join(modulePath, PLUGIN_HOST_SHIM_FILE), hostShimSource());
const probe = spawnSync("node", ["--experimental-wasm-jspi", "--input-type=module", "--eval", PLUGIN_DESCRIPTOR_PROBE_SOURCE, entry], { encoding: "utf8", maxBuffer: 1 << 20, cwd: root });
if (probe.status !== 0) throw new Error(probe.error?.message ?? probe.stderr.slice(-4000));
const descriptor = finalizePluginDescriptor(Buffer.from(probe.stdout.trim(), "base64"), "process-extension-robotic");
console.log(`Robotic descriptor decoded from the isolated browser component (${descriptor.pack.byteLength} bytes)`);
