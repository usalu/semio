import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const repoRoot = process.cwd();
const cut = "/Users/ueli/.l/3f08/c/83454078fa55";
const source = join(cut, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle");
const dependencyRoot = resolve(".cache/b/d/m/j/5f90e628af1956567810");
const component = resolve(".cache/b/p/m/browser/prototype/component-models/8239d4335fedfd32295e84b6/dc08745df2278bbfd2cb1409/📦️component.wasm");
const expectedComponentDigest = "7e49cfc07fc91c6e0f7c2167750fedcf9e5a335193ba286dfc99f718d3a24473";
const digest = bytes => createHash("sha256").update(bytes).digest("hex");
if (digest(readFileSync(component)) !== expectedComponentDigest) throw Error("Unexpected linked prototype component");
const load = name => import(pathToFileURL(join(source, name)).href);
const { rewritePreview2ShimImports, transpilePluginComponentModulesAsync } = await load("🏗️materialization/🟦️.ts");
const { ensurePreview2ShimVendorAt, requirePreview2DependencyIdentityV1 } = await load("🏗️materialization/🩹️preview2-shim-patches/🟦️.ts");
const { hostShimSource } = await load("🏗️materialization/🪢️host-shim-source/🟦️.ts");
const { PLUGIN_HOST_SHIM_FILE } = await load("🏗️materialization/🧾️contract/🟦️.ts");
const { PLUGIN_DESCRIPTOR_PROBE_SOURCE, finalizePluginDescriptor } = await load("🛂️descriptor/🟦️.ts");
const execution = join(cut, "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts");
const { startToolV1 } = await import(pathToFileURL(execution).href);

const scratch = join(import.meta.dir, "🗑️generated", "linked-descriptor");
const vendor = join(scratch, "vendor");
const moduleRoot = join(scratch, "module");
const base = "semio_hub_layout_component";
const modulePath = join(moduleRoot, base + ".js");
mkdirSync(scratch, { recursive: false });
requirePreview2DependencyIdentityV1(cut, dependencyRoot);
ensurePreview2ShimVendorAt(vendor, dependencyRoot);
console.log("Transpiling the retained linked component into isolated test scratch");
await transpilePluginComponentModulesAsync(component, moduleRoot, base, { repoRoot, mode: "prototype", preview2VendorDir: vendor });
rewritePreview2ShimImports(modulePath, vendor);
writeFileSync(join(moduleRoot, PLUGIN_HOST_SHIM_FILE), hostShimSource());
console.log("Running the unmodified production descriptor probe against the repaired shim");
const child = startToolV1("node", ["--v8-pool-size=1", "--experimental-wasm-jspi", "--input-type=module", "--eval", PLUGIN_DESCRIPTOR_PROBE_SOURCE, modulePath], {
  cwd: repoRoot,
  env: { ...process.env, UV_THREADPOOL_SIZE: "1" },
  timeout: 120_000,
  killSignal: "SIGTERM",
  stdio: ["ignore", "pipe", "inherit"],
});
const stdout = [];
child.stdout.on("data", data => stdout.push(data));
const status = await new Promise((accept, reject) => {
  child.once("error", reject);
  child.once("close", accept);
});
if (status !== 0) throw Error("Descriptor probe exited " + status);
const answer = Buffer.concat(stdout).toString("utf8").trim();
if (!/^[A-Za-z0-9+/]+={0,2}$/u.test(answer)) throw Error("Expected base64 descriptor");
const { pack, json } = finalizePluginDescriptor(Buffer.from(answer, "base64"), "layout");
writeFileSync(join(scratch, "descriptor.json"), json);
console.log(JSON.stringify({ retainedComponentSha256: expectedComponentDigest, shimSourceCut: cut, packSha256: digest(pack), packBytes: pack.byteLength, pluginId: JSON.parse(json).manifest.pluginId }));
