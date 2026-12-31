/** 🧩️ Materializes one plain-Cargo Remodel component as a private browser module folder with the release source's own transpile, optimize, probe and bridge functions. Its receipt is a ticket build receipt: `provenanceSha256` digests `🧾️ticket-build.json`, not a release unit graph. */
import { createHash } from "node:crypto";
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join, relative, resolve, sep } from "node:path";
import { parseArgs } from "node:util";

const { values: options } = parseArgs({ options: { source: { type: "string" }, out: { type: "string" }, component: { type: "string" }, transpiled: { type: "string" }, shared: { type: "string" }, transpiler: { type: "string" }, optimizer: { type: "string" }, toolchain: { type: "string" }, "expect-descriptor": { type: "string" } } });
const { source, out, component, transpiled, shared, transpiler, optimizer, toolchain } = options;
const optimizerProfile = process.env.SEMIO_REMODEL_WASM_PROFILE ?? "size";
if (optimizerProfile !== "size" && optimizerProfile !== "moderate") throw Error("Unknown WebAssembly optimization profile");

if (!source || !out || !shared || !optimizer || !!component === !!transpiled || (component && (!transpiler || !toolchain))) throw Error("usage: --source --out --shared --optimizer (--component --transpiler --toolchain | --transpiled)");

const plugin = join(resolve(source), "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin");
const materialization = join(plugin, "🌐️browser-bundle/🏗️materialization");
const load = (path: string) => import(path);
const [transpile, wasmOpt, shim, bridge, descriptors, receipts, sources, strip, transpileReceipts, stageCache, native, imports] = await Promise.all([
  load(join(materialization, "🟦️.ts")),
  load(join(materialization, "🪶️wasm-opt/🟦️.ts")),
  load(join(materialization, "🪢️host-shim-source/🟦️.ts")),
  load(join(materialization, "🌉️component-bridge-source/🟦️.ts")),
  load(join(plugin, "🌐️browser-bundle/🛂️descriptor/🟦️.ts")),
  load(join(plugin, "🖨️describe/🏷️component-receipt/🟦️.ts")),
  load(join(plugin, "🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts")),
  load(join(materialization, "🪶️strip-debug/🟦️.ts")),
  load(join(materialization, "🧾️transpile-receipt/🟦️.ts")),
  load(join(resolve(source), "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts")),
  load(join(materialization, "🦀️native-transpile/🟦️.ts")),
  load(join(plugin, "🌐️browser-bundle/🕸️imports/🟦️.ts")),
]);

const base = "semio_hub_remodel_component", id = "remodel";
const sha = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
const fileSha = (path: string) => sha(readFileSync(path));
const output = resolve(out), module = join(output, "📸️remodel"), vendor = join(output, imports.PREVIEW2_VENDOR_RELATIVE), work = join(output, ".work");
const original = join(resolve(shared), "📸️remodel"), cache = join(output, "..", "cores");
mkdirSync(cache, { recursive: true });
rmSync(output, { recursive: true, force: true });
mkdirSync(work, { recursive: true });
cpSync(join(resolve(shared), "🪞️vendor"), join(output, "🪞️vendor"), { recursive: true });
cpSync(join(resolve(shared), "🧵️shard"), join(output, "🧵️shard"), { recursive: true });
let clock = performance.now();
const step = (name: string) => { const now = performance.now(); console.log(`[native-module] ${name}: ${((now - clock) / 1000).toFixed(1)} s`); clock = now; };
const environment = { ...process.env, ...(transpiler ? { SEMIO_NATIVE_TRANSPILE_BIN: resolve(transpiler) } : {}) };
const context = { repoRoot: resolve(source), mode: "release" as const, environment, preview2VendorDir: vendor, wasmOptBin: resolve(optimizer), ...(process.env.BINARYEN_CORES ? { cores: Number(process.env.BINARYEN_CORES) } : {}) };

let stripped: string | undefined, raw: Buffer | undefined, linkedIdentity = {}, cut = transpiled ? resolve(transpiled) : join(work, "transpiled");
if (component) {
  const linked = readFileSync(component), named = join(work, "component.wasm");
  linkedIdentity = { linkedComponentSha256: sha(linked), linkedComponentBytes: linked.length };
  raw = Buffer.from(strip.stripWasmDebugSectionsV1(linked, true));
  stripped = sha(strip.stripWasmDebugSectionsV1(raw));
  writeFileSync(named, raw);
  console.log(`[native-module] linked component ${linked.length} bytes, without debug and name sections ${raw.length} bytes`);
  await transpile.transpilePluginComponentModulesAsync(named, cut, base, context);
  step("transpile");
}
const inputs = wasmOpt.pluginCoreModuleFilesV1(cut, base) as string[];
if (!inputs.length) throw Error(`no transpiled cores in ${cut}`);
mkdirSync(module);
cpSync(cut, module, { recursive: true, filter: path => !path.endsWith("entry.json") });
const rows = (directory: string) => (readdirSync(directory, { recursive: true, withFileTypes: true }).filter(entry => entry.isFile()).map(entry => join(entry.parentPath, entry.name))).map(path => ({ path: relative(directory, path).split(sep).join("/"), sha256: fileSha(path), bytes: readFileSync(path).length })).sort((left, right) => left.path < right.path ? -1 : 1);
const transpiledRows = rows(module);
const optimizerIdentity = sha(readFileSync(resolve(optimizer)));
const optimizerVersion = spawnSync(resolve(optimizer), ["--version"], { encoding: "utf8" }).stdout.trim();
const { captureOwnedCommandV1 } = await load(join(resolve(source), "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts"));
const optimized: { core: string; observation: unknown }[] = [];
const observe = (key: unknown, files: unknown) => ({ key, digest: stageCache.stageKeyDigestV1(key), files });
for (const core of inputs) {
  const path = join(module, core), input = fileSha(path);
  const { command, args: policyArgs } = wasmOpt.pluginWasmOptToolV1(context, wasmOpt.pluginCoreExtentV1(path), base);
  const args = optimizerProfile === "moderate" ? policyArgs.map((arg: string) => arg === "-Oz" ? "-O1" : arg) : policyArgs;
  const kept = join(cache, sha([input, optimizerIdentity, ...args].join("\n")) + ".wasm");
  if (!existsSync(kept)) {
    await captureOwnedCommandV1(command, [path, ...args, "-o", path + ".opt"], context.repoRoot, {
      env: { ...environment, ...(context.cores === undefined ? {} : { BINARYEN_CORES: String(context.cores) }) },
    });
    renameSync(path + ".opt", kept);
  } else console.log(`[native-module] ${core}: reusing the optimized core of identical input, optimizer and arguments`);
  cpSync(kept, path);
  const row = { path: "core.wasm", sha256: fileSha(path), bytes: readFileSync(path).length };
  optimized.push({ core, observation: observe({ stage: "optimize", schemaVersion: 2, inputs: { core: input }, tools: { "wasm-opt": optimizerVersion, binary: optimizerIdentity, args: args.join(" ") } }, [row]) });
  console.log(`[native-module] ${core} ${input} -> ${row.sha256} ${row.bytes} bytes`);
  step(`wasm-opt ${core}`);
}
writeFileSync(join(module, "🟨️.js"), shim.hostShimSource());
transpile.rewritePreview2ShimImports(join(module, `${base}.js`), vendor);

const probe = spawnSync("node", ["--experimental-wasm-jspi", "--input-type=module", "--eval", descriptors.PLUGIN_DESCRIPTOR_PROBE_SOURCE, join(module, `${base}.js`)], { encoding: "utf8", maxBuffer: 16 * 1024 * 1024, timeout: 240_000 });
if (probe.status !== 0) throw Error(`component describe() failed (${probe.status ?? probe.signal}): ${probe.stderr.slice(-4000)}`);
const semantic = Buffer.from(probe.stdout.trim(), "base64");
const descriptor = descriptors.finalizePluginDescriptor(semantic, id), parsed = JSON.parse(descriptor.json);
const expected = options["expect-descriptor"];
if (expected && !readFileSync(expected).equals(Buffer.from(descriptor.pack))) throw Error(`FATAL: the component's describe() differs from the expected descriptor ${expected}`);
const previous = join(original, "🛂️.descriptor.semio");
console.log(`[native-module] descriptor ${sha(descriptor.pack)} ${existsSync(previous) && readFileSync(previous).equals(Buffer.from(descriptor.pack)) ? "equals" : "DIFFERS from"} the shared release module's`);
step("describe probe");
writeFileSync(join(module, "🛂️.descriptor.semio"), descriptor.pack);
writeFileSync(join(module, "🔣️.json"), descriptor.json);
writeFileSync(join(module, "🌉️bridge.js"), bridge.pluginComponentBridgeSource(base, bridge.monolithicComponentTable(parsed, base)));

if (component && raw) {
  const root = resolve(source) + sep;
  const dependencies = readFileSync(component.replace(/\.wasm$/, ".d"), "utf8").split("\n").find(line => line.includes(": "))!;
  const paths = dependencies.slice(dependencies.indexOf(": ") + 2).split(/(?<!\\) /).map(path => resolve(path.replaceAll("\\ ", " "))).filter(path => path.startsWith(root) && existsSync(path));
  const cutSources = sources.componentSourcesV1([...new Set(paths)].map(path => [path.slice(root.length).split(sep).join("/"), fileSha(path)]));
  const built = statSync(component).mtimeMs, newer = [...new Set(paths)].filter(path => statSync(path).mtimeMs > built);
  if (newer.length) console.warn(`[native-module] WARNING: ${newer.length} component sources changed after the component was built, first ${newer[0]}`);
  const ticket = JSON.stringify({ sourcesChangedAfterBuild: newer.length, kind: "ticket-build-not-a-release-receipt", source: resolve(source), rawComponentSha256: sha(raw), rawComponentBytes: raw.length, ...linkedIdentity, sourceTreeDigest: cutSources.sourceTreeDigest, sourceRows: cutSources.rows.length, toolchain }) + "\n";
  writeFileSync(join(output, "🧾️ticket-build.json"), ticket);
  const receipt = receipts.encodeComponentReceiptV1({ schema: receipts.COMPONENT_RECEIPT_SCHEMA_ID, pluginId: id, packageId: "semio:remodel", profile: "release", target: receipts.COMPONENT_TARGET, wasmSha256: sha(raw), wasmBytes: raw.length, semanticDescriptorSha256: sha(semantic), toolchain: receipts.rustToolchainIdentityFromVersionV1(toolchain), sourceTreeDigest: cutSources.sourceTreeDigest, provenanceSha256: sha(ticket) });
  receipts.parseComponentReceiptV1(receipt);
  const key = { stage: "transpile", schemaVersion: 3, inputs: { component: stripped }, tools: { materialization: sha(["🟦️.ts", "🧬️jco-module-rewrites/🟦️.ts", "🧾️contract/🟦️.ts", "🦀️native-transpile/🟦️.ts"].map(name => fileSha(join(materialization, name))).join("\n")), base, "native-transpile": fileSha(resolve(transpiler!)), maps: sha(native.PLUGIN_COMPONENT_IMPORT_MAPS_V1.join("\n")) } };
  writeFileSync(join(module, "🧾️receipt.json"), receipt);
  writeFileSync(join(module, "🧾️sources.json"), sources.encodeComponentSourcesV1(cutSources));
  writeFileSync(join(module, "🧾️transpile.json"), JSON.stringify(transpileReceipts.admitTranspileReceiptV1({ version: 1, profile: "release", componentReceiptSha256: sha(receipt), rawComponentSha256: sha(raw), strippedComponentSha256: stripped, transpile: observe(key, transpiledRows), optimized })) + "\n");
} else {
  for (const name of ["🧾️receipt.json", "🧾️sources.json", "🧾️transpile.json"]) cpSync(join(original, name), join(module, name));
  const admitted = transpileReceipts.admitTranspileReceiptV1(JSON.parse(readFileSync(join(module, "🧾️transpile.json"), "utf8")));
  transpileReceipts.verifyPublishedCoresV1(admitted, inputs.map(core => ({ path: core, sha256: fileSha(join(module, core)), bytes: readFileSync(join(module, core)).length })));
  console.log("[native-module] proof mode: cores equal the existing release transpile receipt");
}
if (process.env.SEMIO_OFFLOAD_WASM) cpSync(resolve(process.env.SEMIO_OFFLOAD_WASM), join(module, "offload.wasm"));
const owner = "🌎️hub/🧩️compositions/📸️remodel/🧩️component/📦️packages/🦀️rust/Cargo.toml:browser";
writeFileSync(join(module, ".semio-artifact.json"), JSON.stringify({ version: 1, owner, files: rows(module).map(row => row.path) }) + "\n");
rmSync(work, { recursive: true, force: true });
writeFileSync(join(output, "core.sha256"), fileSha(join(module, `${base}.core.wasm`)) + "\n");
step("receipts");
