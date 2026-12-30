/** 🧩️ Publishes a built plugin component as browser modules into the products root of the stage, with the transpile, host shim, bridge and receipt code of that same stage, so host page and component come from one source state: first the shared preview2 vendor files and shard worker, then the component. Usage: `bun stage-component.ts <stage> <pluginId> <component.wasm | published module folder>`; a folder of already published browser modules (a receipt next to the transpiled files) is cloned instead of transpiled.
 * @see https://github.com/bytecodealliance/jco */
import { createHash } from "node:crypto";
import { cpSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";

const [root, pluginId, wasm] = process.argv.slice(2) as [string, string, string];
const bundle = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle");
const materialization = join(bundle, "🏗️materialization");
const modules = join(root, ".cache/b/p/m/browser/prototype/modules");
const walk = (directory: string, prefix = ""): string[] => readdirSync(directory, { withFileTypes: true }).flatMap(entry => entry.isDirectory() ? walk(join(directory, entry.name), `${prefix}${entry.name}/`) : [`${prefix}${entry.name}`]).sort();
const { ensurePreview2ShimVendorAt } = await import(join(materialization, "🩹️preview2-shim-patches/🟦️.ts"));
const { shardWorkerSource } = await import(join(materialization, "🧵️shard-worker-source/🟦️.ts"));
const { transpilePluginComponentModulesAsync, rewritePreview2ShimImports } = await import(join(materialization, "🟦️.ts"));
const { hostShimSource } = await import(join(materialization, "🪢️host-shim-source/🟦️.ts"));
const { pluginComponentBridgeSource } = await import(join(materialization, "🌉️component-bridge-source/🟦️.ts"));
const { PLUGIN_HOST_SHIM_FILE, SHARD_WORKER_FILE } = await import(join(materialization, "🧾️contract/🟦️.ts"));
const { PREVIEW2_VENDOR_RELATIVE } = await import(join(bundle, "🕸️imports/🟦️.ts"));
const { PLUGIN_DESCRIPTOR_PROBE_SOURCE, finalizePluginDescriptor } = await import(join(bundle, "🛂️descriptor/🟦️.ts"));
const { encodeComponentReceiptV1, parseComponentReceiptV1 } = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🟦️.ts"));
const { MODULE_BRIDGE_FILE, MODULE_SHARD_DIRECTORY } = await import("@semio-tech/plugin-registry/deployment");
const rows = JSON.parse(readFileSync(join(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🗂️sources.json"), "utf8")) as { pluginId: string; packageId: string; cratePath: string; packageName: string; wasmOut: string; directoryName: string }[];
const row = rows.find(candidate => candidate.pluginId === pluginId);
if (!row) throw Error(`Unknown plugin ${pluginId}`);

const scratch = join(root, ".cache/b/p/m/tmp/stage-component");
rmSync(scratch, { recursive: true, force: true });
const vendor = join(scratch, "vendor"), shard = join(scratch, "shard");
mkdirSync(shard, { recursive: true });
ensurePreview2ShimVendorAt(vendor, root);
writeFileSync(join(shard, SHARD_WORKER_FILE), shardWorkerSource());
for (const [relativePath, owner, source] of [[PREVIEW2_VENDOR_RELATIVE, "browser-support:preview2", vendor], [MODULE_SHARD_DIRECTORY, "browser-support:shard", shard]] as const) {
  const target = join(modules, relativePath);
  rmSync(target, { recursive: true, force: true });
  mkdirSync(target, { recursive: true });
  cpSync(source, target, { recursive: true });
  writeFileSync(join(target, ".semio-artifact.json"), JSON.stringify({ version: 1, owner, files: walk(source) }));
  console.log(`published ${relativePath}`);
}
rmSync(scratch, { recursive: true, force: true });

const final = join(modules, row.directoryName);
if (statSync(wasm).isDirectory()) {
  rmSync(final, { recursive: true, force: true });
  if (Bun.spawnSync(["cp", "-cR", wasm, final]).exitCode !== 0) cpSync(wasm, final, { recursive: true });
  console.log(`cloned ${pluginId} -> ${relative(root, final)}`);
  process.exit(0);
}
const base = row.packageName.replaceAll("-", "_"), staging = `${final}.staging`;
rmSync(staging, { recursive: true, force: true });
mkdirSync(staging, { recursive: true });
console.log(`transpiling ${pluginId} (${statSync(wasm).size} bytes)`);
await transpilePluginComponentModulesAsync(wasm, staging, base, { repoRoot: root, mode: "prototype", preview2VendorDir: join(modules, PREVIEW2_VENDOR_RELATIVE) });
writeFileSync(join(staging, PLUGIN_HOST_SHIM_FILE), hostShimSource());
rewritePreview2ShimImports(join(staging, `${base}.js`), join(modules, PREVIEW2_VENDOR_RELATIVE));
const probe = Bun.spawnSync(["node", "--experimental-wasm-jspi", "--input-type=module", "--eval", PLUGIN_DESCRIPTOR_PROBE_SOURCE, join(staging, `${base}.js`)], { cwd: root, maxBuffer: 64 << 20 });
if (probe.exitCode !== 0) throw Error(`describe() probe failed (${probe.exitCode}): ${probe.stderr.toString().slice(-4000)}`);
const semantic = Buffer.from(probe.stdout.toString().trim(), "base64");
const descriptor = finalizePluginDescriptor(semantic, pluginId);
const wasmBytes = readFileSync(wasm);
const sha = (value: Uint8Array | string): string => createHash("sha256").update(value).digest("hex");
const receipt = {
  schema: "semio.plugin.component-receipt/v1", pluginId, packageId: row.packageId, profile: "prototype", target: "wasm32-wasip2",
  wasmSha256: sha(wasmBytes), wasmBytes: wasmBytes.byteLength, semanticDescriptorSha256: sha(semantic),
  toolchain: "rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)",
  sourceTreeDigest: sha(`native:${row.cratePath}`), provenanceSha256: sha(`native-stage:${wasmBytes.byteLength}`),
};
const receiptText = (() => { try { return encodeComponentReceiptV1(parseComponentReceiptV1(encodeComponentReceiptV1(receipt))); } catch { return `${JSON.stringify(receipt, null, 2)}\n`; } })();
writeFileSync(join(staging, "🛂️.descriptor.semio"), descriptor.pack);
writeFileSync(join(staging, "🔣️.json"), descriptor.json);
writeFileSync(join(staging, MODULE_BRIDGE_FILE), pluginComponentBridgeSource(base, row.wasmOut));
writeFileSync(join(staging, "🧾️receipt.json"), receiptText);
const files = walk(staging).filter(name => name !== ".semio-artifact.json");
writeFileSync(join(staging, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: `${row.cratePath}/Cargo.toml:browser`, files }));
rmSync(final, { recursive: true, force: true });
renameSync(staging, final);
console.log(`published ${pluginId} -> ${relative(root, final)} (${files.length} files)`);
