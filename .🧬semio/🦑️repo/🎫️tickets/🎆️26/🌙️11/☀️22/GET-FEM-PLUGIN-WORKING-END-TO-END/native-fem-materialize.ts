/** 🧪️ Native fallback publication of the FEM browser module: transpiles a fresh `semio_hub_fem_component.wasm` with the repo's own native
 * transpile and jco module rewrites and regenerates the finalized descriptor pair, bridge, host shim and receipt digest of the published module,
 * plus the shared shard worker the bridge requires (the native counterpart of `framework-plugin-web:support`).
 * Usage: bun native-fem-materialize.ts <component.wasm> [--preview] */
import { createHash } from "node:crypto";
import { cpSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
const materialization = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization";
const { rewritePreview2ShimImports } = await import(`${materialization}/🟦️.ts`);
const { nativeTranspileArgsV1, nativeTranspileBinaryV1, PLUGIN_COMPONENT_IMPORT_MAPS_V1 } = await import(`${materialization}/🦀️native-transpile/🟦️.ts`);
const { pluginComponentBridgeSource } = await import(`${materialization}/🌉️component-bridge-source/🟦️.ts`);
const { hostShimSource } = await import(`${materialization}/🪢️host-shim-source/🟦️.ts`);
const { shardWorkerSource } = await import(`${materialization}/🧵️shard-worker-source/🟦️.ts`);
const { SHARD_WORKER_FILE } = await import(`${materialization}/🧾️contract/🟦️.ts`);
const { finalizePluginDescriptor } = await import(`${materialization}/../🛂️descriptor/🟦️.ts`);
const { rewriteJcoAsyncResultLiftingAt, rewriteJcoComponentFactoryAt } = await import(`${materialization}/🧬️jco-module-rewrites/🟦️.ts`);

const repoRoot = resolve(import.meta.dir, "../../../../../../..");
const base = "semio_hub_fem_component", artifact = process.argv[2]!;
const modules = join(repoRoot, ".cache/b/p/m/browser/prototype/modules");
const published = join(modules, "🏗️fem");
const preview = process.argv[3] === "--preview";
const outputModules = preview ? join(import.meta.dir, "🗑️generated", "fem-preview") : modules;
const output = join(outputModules, "🏗️fem");
const out = join(import.meta.dir, "🗑️generated", preview ? "fem-preview-transpile" : "fem-transpile");
const owner = join(repoRoot, "🌎️hub/🧩️compositions/🏗️fem/🧩️component");
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
const transpile = Bun.spawnSync([nativeTranspileBinaryV1(repoRoot, "prototype"), ...nativeTranspileArgsV1(artifact, out, base, PLUGIN_COMPONENT_IMPORT_MAPS_V1)], { stdout: "inherit", stderr: "inherit" });
if (transpile.exitCode !== 0) throw Error(`native transpile failed with ${transpile.exitCode}`);
for (const rewrite of [rewriteJcoAsyncResultLiftingAt, rewriteJcoComponentFactoryAt]) rewrite(join(out, `${base}.js`));
const produced = readdirSync(out, { recursive: true }).map(String).filter(path => statSync(join(out, path)).isFile());
mkdirSync(output, { recursive: true });
for (const file of readdirSync(output)) if (file.startsWith(`${base}.core`) && file.endsWith(".wasm")) rmSync(join(output, file));
rmSync(join(output, "interfaces"), { recursive: true, force: true });
cpSync(out, output, { recursive: true });
rewritePreview2ShimImports(join(output, `${base}.js`), join(outputModules, "🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim"));
const semantic = readFileSync(join(owner, "🛂️.descriptor.semio")), descriptor = finalizePluginDescriptor(semantic, "fem");
writeFileSync(join(output, "🛂️.descriptor.semio"), descriptor.pack);
writeFileSync(join(output, "🔣️.json"), descriptor.json);
writeFileSync(join(output, "🌉️bridge.js"), pluginComponentBridgeSource(base, `${base}.wasm`));
writeFileSync(join(output, "🟨️.js"), hostShimSource());
const bytes = readFileSync(artifact), receipt = JSON.parse(readFileSync(join(published, "🧾️receipt.json"), "utf8"));
receipt.wasmSha256 = createHash("sha256").update(bytes).digest("hex");
receipt.wasmBytes = bytes.byteLength;
receipt.semanticDescriptorSha256 = createHash("sha256").update(semantic).digest("hex");
writeFileSync(join(output, "🧾️receipt.json"), JSON.stringify(receipt, null, 2) + "\n");
const manifest = JSON.parse(readFileSync(join(published, ".semio-artifact.json"), "utf8"));
manifest.files = [...new Set([...manifest.files.filter((file: string) => !file.startsWith("interfaces/") && !(file.startsWith(`${base}.core`) && file.endsWith(".wasm"))), ...produced.map(path => path.replaceAll("\\", "/"))])].sort();
writeFileSync(join(output, ".semio-artifact.json"), JSON.stringify(manifest));
const shardOutput = join(outputModules, "🧵️shard");
mkdirSync(shardOutput, { recursive: true });
writeFileSync(join(shardOutput, SHARD_WORKER_FILE), shardWorkerSource());
console.log(JSON.stringify({ produced: produced.length, wasmSha256: receipt.wasmSha256, wasmBytes: receipt.wasmBytes }));
