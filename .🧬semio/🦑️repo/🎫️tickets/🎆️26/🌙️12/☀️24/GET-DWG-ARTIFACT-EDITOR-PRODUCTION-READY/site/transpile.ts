/** 🌉️ Turns the two compiled components of the copy into browser modules with the copy's own materialization functions and the finished native transpiler: module, host shim, bridge, descriptor, component receipt and source list, published where the bundle step reads them. No wasm-opt. `repo <this file> <copy> <cargo target> [--check]` */
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, renameSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

const [copyArgument, targetArgument] = process.argv.slice(2), check = process.argv.includes("--check");
const copy = resolve(copyArgument!), target = resolve(targetArgument!);
const plugin = `${copy}/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, materialization = `${plugin}/🌐️browser-bundle/🏗️materialization`, describe = `${plugin}/🖨️describe/🏷️component-receipt`;
const load = (path: string) => import(path);
const [main, rewrites, native, shim, bridge, contract, descriptorModule, receipts, sourcesModule, discovery, deployment, imports] = await Promise.all([
  load(`${materialization}/🟦️.ts`), load(`${materialization}/🧬️jco-module-rewrites/🟦️.ts`), load(`${materialization}/🦀️native-transpile/🟦️.ts`), load(`${materialization}/🪢️host-shim-source/🟦️.ts`),
  load(`${materialization}/🌉️component-bridge-source/🟦️.ts`), load(`${materialization}/🧾️contract/🟦️.ts`), load(`${plugin}/🌐️browser-bundle/🛂️descriptor/🟦️.ts`), load(`${describe}/🟦️.ts`),
  load(`${describe}/🌳️sources/🟦️.ts`), load(`${plugin}/📇️registry/🔎️discovery/🟦️.ts`), load(`${plugin}/📇️registry/📦️deployment/🟦️.ts`), load(`${plugin}/🌐️browser-bundle/🕸️imports/🟦️.ts`),
]);
const hash = (bytes: string | Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const modules = join(copy, ".cache/b/p/m/browser/release/modules"), binary = native.nativeTranspilePublicationPathV1(copy, "release", process.platform);
const owners = ["🌎️hub/🧩️compositions/🗄️stdio/🧩️component", "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧩️component"].map((root) => discovery.parseComponentSourceOwnerV1(join(copy, root, "📦️packages/🦀️rust/Cargo.toml"), copy));
if (!existsSync(binary)) throw Error(`no native transpiler at ${binary}`);
if (check) { for (const owner of owners) console.log(`${owner.pluginId}: ${owner.wasmOut} -> ${owner.directoryName}`); process.exit(0); }

function run(command: string[]): string {
  const result = Bun.spawnSync(command, { cwd: copy, stdout: "pipe", stderr: "pipe", maxBuffer: 64 * 1024 * 1024 });
  if (result.exitCode !== 0) throw Error(`${command[0]} failed (${result.exitCode}): ${result.stderr.toString().slice(-4000)}`);
  return result.stdout.toString();
}

function sources(dependencies: string): [string, string][] {
  const files = readFileSync(dependencies, "utf8").split("\n").flatMap((line) => line.slice(line.indexOf(": ") + 2).split(/(?<!\\) /)).map((path) => path.replaceAll("\\ ", " ")).filter(Boolean);
  const own = ["Cargo.toml", "rust-toolchain.toml", ".cargo/config.toml", "🌎️hub/Cargo.toml", "🌎️hub/Cargo.lock"].map((path) => join(copy, path));
  return [...new Set([...own, ...files])].filter((path) => path.startsWith(copy + "/") && existsSync(path) && statSync(path).isFile()).map((path) => [relative(copy, path), hash(readFileSync(path))]);
}

for (const owner of owners) {
  const wasm = join(target, "wasm32-wasip2/release", owner.wasmOut), base = owner.packageName.replaceAll("-", "_");
  if (!existsSync(wasm)) throw Error(`not compiled: ${wasm}`);
  mkdirSync(modules, { recursive: true });
  const output = join(modules, owner.directoryName), work = mkdtempSync(join(modules, ".tmp-"));
  console.log(`${owner.pluginId}: transpile ${statSync(wasm).size} bytes`);
  run([binary, ...native.nativeTranspileArgsV1(wasm, work, base, native.PLUGIN_COMPONENT_IMPORT_MAPS_V1)]);
  const entry = join(work, `${base}.js`);
  rewrites.rewriteJcoAsyncResultLiftingAt(entry);
  rewrites.rewriteJcoComponentFactoryAt(entry);
  writeFileSync(join(work, contract.PLUGIN_HOST_SHIM_FILE), shim.hostShimSource());
  main.rewritePreview2ShimImports(entry, join(modules, imports.PREVIEW2_VENDOR_RELATIVE));
  console.log(`${owner.pluginId}: describe`);
  const semantic = Buffer.from(run(["node", "--experimental-wasm-jspi", "--input-type=module", "--eval", descriptorModule.PLUGIN_DESCRIPTOR_PROBE_SOURCE, entry]).trim(), "base64");
  const descriptor = descriptorModule.finalizePluginDescriptor(semantic, owner.pluginId), parsed = JSON.parse(descriptor.json);
  const listed = sourcesModule.componentSourcesV1(sources(join(target, "wasm32-wasip2/release", owner.wasmOut.replace(/\.wasm$/, ".d")))), bytes = readFileSync(wasm);
  const receipt = { schema: "semio.plugin.component-receipt/v1", pluginId: owner.pluginId, packageId: owner.packageId, profile: "release", target: "wasm32-wasip2", wasmSha256: hash(bytes), wasmBytes: bytes.length, semanticDescriptorSha256: hash(semantic), toolchain: receipts.rustToolchainIdentityV1(copy), sourceTreeDigest: listed.sourceTreeDigest, provenanceSha256: hash(JSON.stringify([listed.sourceTreeDigest, hash(bytes)])) };
  for (const [name, value] of [["🛂️.descriptor.semio", descriptor.pack], ["🔣️.json", descriptor.json], [receipts.COMPONENT_RECEIPT_FILE, receipts.encodeComponentReceiptV1(receipt)], [sourcesModule.COMPONENT_SOURCES_FILE, sourcesModule.encodeComponentSourcesV1(listed)], [deployment.MODULE_BRIDGE_FILE, bridge.pluginComponentBridgeSource(base, bridge.monolithicComponentTable(parsed, base))]] as const) writeFileSync(join(work, name), value);
  const files = [...new Bun.Glob("**/*").scanSync({ cwd: work, onlyFiles: true, dot: true })].sort();
  writeFileSync(join(work, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: deployment.componentModuleOwnerV1(owner.cratePath), files }) + "\n");
  if (existsSync(output)) renameSync(output, `${work}-previous`);
  renameSync(work, output);
  const root = dirname(dirname(join(copy, owner.cratePath)));
  writeFileSync(join(root, "🛂️.descriptor.semio"), descriptor.pack);
  writeFileSync(join(root, "🔣️.json"), descriptor.json);
  console.log(`${owner.pluginId}: ${files.length} files, apps ${JSON.stringify(parsed.manifest?.apps?.map((app: { id: string }) => app.id) ?? [])}`);
}
