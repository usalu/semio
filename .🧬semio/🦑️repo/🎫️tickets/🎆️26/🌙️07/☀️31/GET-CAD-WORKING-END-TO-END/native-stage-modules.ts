import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { isAbsolute, join, relative, resolve } from "node:path";
import { fileSha256V1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts";
import { discoverPluginBuildTargets } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
import { transpilePluginComponentModulesAsync, rewritePreview2ShimImports } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🟦️.ts";
import { PLUGIN_HOST_SHIM_FILE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts";
import { hostShimSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts";
import { monolithicComponentTable, pluginComponentBridgeSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";
import { PLUGIN_DESCRIPTOR_PROBE_SOURCE, finalizePluginDescriptor } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🛂️descriptor/🟦️.ts";
import { MODULE_BRIDGE_FILE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { ensurePreview2ShimVendorAt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🩹️preview2-shim-patches/🟦️.ts";
import { shardWorkerSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";
import { SHARD_WORKER_FILE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts";
import { MODULE_SHARD_DIRECTORY } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";
import { developmentRuntimeRoot, nextActivationReceipt, publishActivationReceipt, readActivationReceipt, ACTIVATION_RECEIPT_FILE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import { EXTENSION_INSTALL_META } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🟦️.ts";
import { MODULE_EXTENSION_ROUTE, MODULE_PLUGIN_ROUTE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { rewritePreview2ShimImportSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";
import { COMPONENT_RECEIPT_FILE, encodeComponentReceiptV1, rustToolchainIdentityV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🟦️.ts";

/** 🏭️ Native cad stager: materializes built cad-closure wasm into the prototype plugin-modules root exactly as the build driver's transpile, assemble, probe and publish stages do, without the repo graph.
 * Usage: `bun native-stage-modules.ts [pluginId…]` from the workspace root after `native-wasm-build.sh`.
 * @see ./native-wasm-build.sh */

const root = process.cwd(), ticket = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END"), mode = "prototype" as const;
const privateRoot = process.env.CAD_NATIVE_STAGE_PRIVATE_ROOT;
if (privateRoot !== undefined) { const inside = relative(join(ticket, "🗑️generated"), resolve(privateRoot)); if (!isAbsolute(privateRoot) || inside === "" || inside.startsWith("..") || isAbsolute(inside)) throw Error("Private stage must be inside ticket generated output"); }
const modules = privateRoot === undefined ? join(root, ".cache/b/p/m/browser", mode, "modules") : join(privateRoot, "modules"), vendor = join(modules, PREVIEW2_VENDOR_RELATIVE);
const exported = join(ticket, "🗑️generated/native-wasm"), built = (base: string) => [privateRoot !== undefined && base === "semio_hub_cad_component" && process.env.CAD_NATIVE_STAGE_CAD_WASM ? process.env.CAD_NATIVE_STAGE_CAD_WASM : join(exported, `${base}.wasm`)].find(existsSync);
const wanted = new Set(process.argv.length > 2 ? process.argv.slice(2) : ["cad", "cad-extension-aec-building", "cad-extension-spatial-shape", "cad-extension-aec-building-structure", "cad-extension-aec-building-energy"]);
if (privateRoot !== undefined && (wanted.size !== 1 || !wanted.has("cad") || !process.env.CAD_NATIVE_STAGE_CAD_WASM || !isAbsolute(process.env.CAD_NATIVE_STAGE_CAD_WASM))) throw Error("Private stage requires exactly the explicit CAD component");
const owners = discoverPluginBuildTargets(root).filter((row) => wanted.has(row.pluginId));
if (privateRoot !== undefined && (owners.length !== 1 || owners[0]?.pluginId !== "cad")) throw Error("Exactly one CAD component owner required");
const sha = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
const completed: { pluginId: string; artifactSha256: string }[] = [];
const environment = { ...process.env, SEMIO_BUILD_MODE: mode };
if (!existsSync(join(vendor, "🤝️bytecode-alliance"))) { mkdirSync(vendor, { recursive: true }); ensurePreview2ShimVendorAt(vendor, root); }
mkdirSync(join(modules, MODULE_SHARD_DIRECTORY), { recursive: true }); writeFileSync(join(modules, MODULE_SHARD_DIRECTORY, SHARD_WORKER_FILE), shardWorkerSource());
for (const owner of owners) {
  const base = owner.packageName.replaceAll("-", "_"), wasm = built(base), directory = owner.directoryName!;
  if (!wasm) throw Error(`missing exported component ${base}.wasm under ${exported}; run native-wasm-build.sh`);
  const work = privateRoot === undefined ? join(ticket, "🗑️generated/native-stage", directory) : join(privateRoot, "work", directory), out = join(work, "transpiled"), stage = join(modules, `.stage-${directory}`);
  rmSync(work, { recursive: true, force: true }); rmSync(stage, { recursive: true, force: true }); mkdirSync(work, { recursive: true }); mkdirSync(stage, { recursive: true });
  console.log(`== ${owner.pluginId} -> ${directory}`);
  await transpilePluginComponentModulesAsync(wasm, out, base, { repoRoot: root, mode, preview2VendorDir: vendor, environment });
  cpSync(out, stage, { recursive: true });
  writeFileSync(join(stage, PLUGIN_HOST_SHIM_FILE), hostShimSource());
  rewritePreview2ShimImports(join(stage, `${base}.js`), vendor);
  const probe = spawnSync("repo", [
    "tools", "exec", "--light", "node", "--",
    "--experimental-wasm-jspi", "--input-type=module", "--eval", PLUGIN_DESCRIPTOR_PROBE_SOURCE, join(stage, `${base}.js`),
  ], { cwd: root, env: environment, encoding: "utf8", maxBuffer: 1 << 28 });
  if (probe.status !== 0) throw Error(`describe() probe failed: ${probe.stderr}`);
  const semantic = Buffer.from(probe.stdout.trim(), "base64"), descriptor = finalizePluginDescriptor(semantic, owner.pluginId);
  const wasmBytes = statSync(wasm).size, wasmSha256 = await fileSha256V1(wasm);
  const receipt = { schema: "semio.plugin.component-receipt/v1", pluginId: owner.pluginId, packageId: owner.packageId, profile: mode, target: "wasm32-wasip2", wasmSha256, wasmBytes, semanticDescriptorSha256: sha(semantic), toolchain: rustToolchainIdentityV1(root), sourceTreeDigest: sha(`native-activation:source:${wasmSha256}`), provenanceSha256: sha(`native-activation:provenance:${wasmSha256}`) };
  writeFileSync(join(stage, "🛂️.descriptor.semio"), descriptor.pack); writeFileSync(join(stage, "🔣️.json"), descriptor.json);
  writeFileSync(join(stage, MODULE_BRIDGE_FILE), pluginComponentBridgeSource(base, monolithicComponentTable(JSON.parse(descriptor.json), base)));
  writeFileSync(join(stage, COMPONENT_RECEIPT_FILE), encodeComponentReceiptV1(receipt as never));
  const committed = join(root, owner.cratePath.replace(/\/📦️packages\/.*$/u, ""), "🛂️.descriptor.semio");
  console.log(`  wasm ${wasmBytes} sha ${receipt.wasmSha256}; descriptor ${descriptor.pack.length} bytes; committed ${existsSync(committed) ? (sha(readFileSync(committed)) === sha(descriptor.pack) ? "MATCH" : "DIFFERS") : "absent"}`);
  const finalDir = join(modules, directory); rmSync(finalDir, { recursive: true, force: true }); renameSync(stage, finalDir);
  if (privateRoot === undefined && owner.role === "extension") {
    const installed = join(developmentRuntimeRoot(root, "cad", mode, "react"), "extensions", directory);
    rmSync(installed, { recursive: true, force: true }); cpSync(finalDir, installed, { recursive: true });
    for (const name of readdirSync(installed)) if (name.endsWith(".js")) writeFileSync(join(installed, name), rewritePreview2ShimImportSource(readFileSync(join(finalDir, name), "utf8"), `../..${MODULE_PLUGIN_ROUTE}/${PREVIEW2_VENDOR_RELATIVE}/`));
    writeFileSync(join(installed, EXTENSION_INSTALL_META), JSON.stringify({ extensionId: owner.pluginId, directoryName: directory, version: "0.0.0-dev", label: owner.pluginId, extends: owner.extends ?? "", moduleUrl: `${MODULE_EXTENSION_ROUTE}/${directory}/${MODULE_BRIDGE_FILE}`, packageHash: sha(readFileSync(join(finalDir, MODULE_BRIDGE_FILE))), installedAt: Date.now() }) + "\n");
  }
  completed.push({ pluginId: owner.pluginId, artifactSha256: sha(readFileSync(join(finalDir, MODULE_BRIDGE_FILE))) });
  console.log(`  staged ${finalDir}: ${readdirSync(finalDir).map((n) => `${n}(${statSync(join(finalDir, n)).size})`).join(" ")}`);
}
if (privateRoot === undefined) {
const receiptDirectory = join(developmentRuntimeRoot(root, "cad", mode, "react"), "activation");
mkdirSync(receiptDirectory, { recursive: true });
const previous = existsSync(join(receiptDirectory, ACTIVATION_RECEIPT_FILE)) ? readActivationReceipt(receiptDirectory) : undefined;
publishActivationReceipt(receiptDirectory, nextActivationReceipt("cad", mode, [...(previous?.plugins.filter((row) => !completed.some((c) => c.pluginId === row.pluginId)) ?? []), ...completed], previous));
console.log(`activation receipt published in ${receiptDirectory}`);
}
