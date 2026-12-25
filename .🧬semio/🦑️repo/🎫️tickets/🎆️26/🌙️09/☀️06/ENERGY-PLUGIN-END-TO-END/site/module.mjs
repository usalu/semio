/** 🧩️ Materializes energy's finished component into an interface source for the bundle (after BIM's planb/module.mjs).
 * usage: bun module.mjs <interface source> <folder of finish-component.ts> <sealed component tree> */
import {copyFileSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {execFileSync} from "node:child_process";
import {join, resolve} from "node:path";

const [R, built, tree] = process.argv.slice(2).map(path => resolve(path));
const live = decodeURIComponent(new URL("../", import.meta.url).pathname).split("/.🧬semio/")[0];
const browser = R + "/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle";
const {transpilePluginComponentModulesAsync, rewritePreview2ShimImports} = await import(browser + "/🏗️materialization/🟦️.ts");
const {hostShimSource} = await import(browser + "/🏗️materialization/🪢️host-shim-source/🟦️.ts");
const {pluginComponentBridgeSource, monolithicComponentTable} = await import(browser + "/🏗️materialization/🌉️component-bridge-source/🟦️.ts");
const {PREVIEW2_VENDOR_RELATIVE} = await import(browser + "/🕸️imports/🟦️.ts");
const base = "semio_hub_energy_component", wasm = join(built, base + ".wasm"), modules = R + "/.cache/b/p/m/browser/prototype/modules", out = join(modules, "🔋️energy");
rmSync(out, {recursive: true, force: true});
mkdirSync(out, {recursive: true});
await transpilePluginComponentModulesAsync(wasm, out, base, {repoRoot: R, mode: "prototype", preview2VendorDir: join(modules, PREVIEW2_VENDOR_RELATIVE), environment: {...process.env, SEMIO_NATIVE_TRANSPILE_BIN: (process.env.ENERGY_TOOLS ?? live + "/.cache/b/p/m/browser/prototype/tools/native-transpile/darwin") + "/semio-native-transpile"}});
rewritePreview2ShimImports(join(out, base + ".js"), join(modules, PREVIEW2_VENDOR_RELATIVE));
writeFileSync(join(out, "🟨️.js"), hostShimSource());
for (const name of ["🔣️.json", "🛂️.descriptor.semio"]) copyFileSync(join(built, name), join(out, name));
writeFileSync(join(out, "🌉️bridge.js"), pluginComponentBridgeSource(base, monolithicComponentTable(JSON.parse(readFileSync(join(out, "🔣️.json"), "utf8")), base)));
const sha = path => createHash("sha256").update(readFileSync(path)).digest("hex");
const version = execFileSync("rustc", ["-vV"], {cwd: tree, encoding: "utf8"}), compiler = key => version.match(new RegExp(`^${key}: (.+)$`, "mu"))[1];
/** 🔗️ A component linked by hand has no unit provenance: its digest binds the sealed tree and the linked bytes. */
const sourceTreeDigest = JSON.parse(readFileSync(join(tree, ".snapshot.json"), "utf8")).digest;
writeFileSync(join(out, "🧾️receipt.json"), JSON.stringify({schema: "semio.plugin.component-receipt/v1", pluginId: "energy", packageId: "semio:energy", profile: "prototype", target: "wasm32-wasip2",
  wasmSha256: sha(wasm), wasmBytes: statSync(wasm).size, semanticDescriptorSha256: sha(join(out, "🛂️.descriptor.semio")), toolchain: `rustc ${compiler("release")} (${compiler("commit-hash")})`,
  sourceTreeDigest, provenanceSha256: createHash("sha256").update(JSON.stringify([sourceTreeDigest, sha(wasm)])).digest("hex")}, null, 2) + "\n");
for (const name of readdirSync(out, {recursive: true})) if (statSync(join(out, name)).isFile()) console.log(statSync(join(out, name)).size, name);
