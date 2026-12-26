/** 📦️ Turns linked component bytes into published browser modules with the repository's own transpile, optimize, shim, probe and bridge steps, without its leases and receipts of a managed build. Usage (cwd: frozen copy, environment of env.sh): bun materialize.ts support | bun materialize.ts <plugin id> <component crate folder> <component.wasm> */
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join, relative } from "node:path";
/** 🪜️ Optimizer passes for a very large core, each short enough to run without a capacity grant; merging similar functions brings the most. https://github.com/WebAssembly/binaryen */
const SMALL_STEPS = ["duplicate-function-elimination remove-unused-module-elements", "remove-unused-brs remove-unused-names optimize-instructions pick-load-signs precompute vacuum", "simplify-locals-nostructure vacuum reorder-locals coalesce-locals vacuum", "simplify-locals reorder-locals merge-blocks optimize-instructions vacuum", "duplicate-function-elimination merge-similar-functions", "code-folding merge-blocks remove-unused-brs vacuum duplicate-function-elimination reorder-functions"];
const root = process.cwd(), plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin", bundle = `${plugin}/🌐️browser-bundle`, web = `${bundle}/🏗️materialization`;
const load = (path: string) => import(join(root, path, "🟦️.ts"));
const sha = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
const [{ builtPluginModulesRootIn }, { PREVIEW2_VENDOR_RELATIVE }, deployment, contract] = await Promise.all([load("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation"), load(`${bundle}/🕸️imports`), load(`${plugin}/📇️registry/📦️deployment`), load(`${web}/🧾️contract`)]);
const modules: string = builtPluginModulesRootIn(root, "release");
const files = (folder: string, base = folder): string[] => readdirSync(folder, { withFileTypes: true }).flatMap((entry) => entry.isDirectory() ? files(join(folder, entry.name), base) : entry.name === ".semio-artifact.json" ? [] : [relative(base, join(folder, entry.name))]).sort();
const own = (folder: string, owner: string) => writeFileSync(join(folder, ".semio-artifact.json"), JSON.stringify({ version: 1, owner, files: files(folder) }));
const run = (command: string, args: string[]) => {
  const result = spawnSync(command, args, { cwd: root, stdio: "inherit", env: process.env });
  if (result.status !== 0) throw Error(`${command} ended with ${result.status ?? result.signal}`);
};
const vendor = join(modules, PREVIEW2_VENDOR_RELATIVE);

if (process.argv[2] === "support") {
  const [{ ensurePreview2ShimVendorAt }, { shardWorkerSource }] = await Promise.all([load(`${web}/🩹️preview2-shim-patches`), load(`${web}/🧵️shard-worker-source`)]), shard = join(modules, deployment.MODULE_SHARD_DIRECTORY);
  for (const folder of [vendor, shard]) { rmSync(folder, { recursive: true, force: true }); mkdirSync(folder, { recursive: true }); }
  ensurePreview2ShimVendorAt(vendor, root);
  writeFileSync(join(shard, contract.SHARD_WORKER_FILE), shardWorkerSource());
  own(vendor, "browser-support:preview2");
  own(shard, "browser-support:shard");
  console.log("support published in", modules);
} else {
  const [, , pluginId, crate, wasm] = process.argv as string[];
  const manifest = Bun.TOML.parse(readFileSync(join(root, crate!, "Cargo.toml"), "utf8")) as { package: { name: string; metadata: { component: { package: string }; semio: { "deployment-directory": string } } } };
  const base = manifest.package.name.replaceAll("-", "_"), work = join(modules, `.work-${pluginId}`), output = join(modules, manifest.package.metadata.semio["deployment-directory"]);
  const [materialization, native, rewrites, strip, optimizer, shim, descriptors, bridge, receipts] = await Promise.all([load(web), load(`${web}/🦀️native-transpile`), load(`${web}/🧬️jco-module-rewrites`), load(`${web}/🪶️strip-debug`), load(`${web}/🪶️wasm-opt`), load(`${web}/🪢️host-shim-source`), load(`${bundle}/🛂️descriptor`), load(`${web}/🌉️component-bridge-source`), load(`${plugin}/🖨️describe/🏷️component-receipt/🧬️schema`)]);
  rmSync(work, { recursive: true, force: true });
  mkdirSync(work, { recursive: true });
  const timed = async <T>(label: string, body: () => T | Promise<T>): Promise<T> => { const start = performance.now(), value = await body(); console.log(`${pluginId} ${label}: ${((performance.now() - start) / 1000).toFixed(1)} s`); return value; };
  await timed("transpile", () => strip.withDebugStrippedTranspileInputV1(wasm, dirname(work), async (input: string) => run(process.env.SEMIO_NATIVE_TRANSPILE_BIN!, [...native.nativeTranspileArgsV1(input, work, base, native.PLUGIN_COMPONENT_IMPORT_MAPS_V1)])));
  rewrites.rewriteJcoAsyncResultLiftingAt(join(work, `${base}.js`));
  rewrites.rewriteJcoComponentFactoryAt(join(work, `${base}.js`));
  if (process.env.SEMIO_WASM_OPT !== "0") await timed("optimize", () => {
    for (const core of optimizer.pluginCoreModuleFilesV1(work, base) as string[]) {
      const path = join(work, core), before = statSync(path).size;
      const policy = optimizer.pluginWasmOptArgsV1(before, undefined, base) as string[];
      for (const step of process.env.SEMIO_WASM_OPT === "steps" ? SMALL_STEPS.map((passes) => [...passes.split(" ").map((pass) => `--${pass}`), ...policy.filter((one) => one.startsWith("--enable-") || one === "--low-memory-unused")]) : [policy]) {
        run(process.env.SEMIO_WASM_OPT_BIN!, [path, ...step, "-o", `${path}.opt`]);
        renameSync(`${path}.opt`, path);
      }
      console.log(`  ${core}: ${(before / 1e6).toFixed(1)} MB to ${(statSync(path).size / 1e6).toFixed(1)} MB`);
    }
  });
  writeFileSync(join(work, contract.PLUGIN_HOST_SHIM_FILE), shim.hostShimSource());
  materialization.rewritePreview2ShimImports(join(work, `${base}.js`), vendor);
  const probe = await timed("describe", () => spawnSync("node", ["--experimental-wasm-jspi", "--input-type=module", "--eval", descriptors.PLUGIN_DESCRIPTOR_PROBE_SOURCE, join(work, `${base}.js`)], { cwd: root, encoding: "utf8", maxBuffer: 64 << 20 }));
  if (probe.status !== 0) throw Error(`describe failed: ${probe.stderr.slice(-4000)}`);
  const semantic = Buffer.from(probe.stdout.trim(), "base64"), descriptor = descriptors.finalizePluginDescriptor(semantic, pluginId), parsed = JSON.parse(descriptor.json), bytes = readFileSync(wasm!);
  const receipt = { schema: receipts.COMPONENT_RECEIPT_SCHEMA_ID, pluginId, packageId: manifest.package.metadata.component.package, profile: "release", target: receipts.COMPONENT_TARGET, wasmSha256: sha(bytes), wasmBytes: bytes.length, semanticDescriptorSha256: sha(semantic), sourceTreeDigest: sha(readFileSync(join(root, "🌎️hub/Cargo.lock"))), provenanceSha256: sha("plain-cargo"), toolchain: /^rustc \S+/u.exec(spawnSync("rustc", ["-V"], { encoding: "utf8" }).stdout)![0] + ` (${/commit-hash: (\S+)/u.exec(spawnSync("rustc", ["-vV"], { encoding: "utf8" }).stdout)![1]})` };
  writeFileSync(join(work, receipts.COMPONENT_RECEIPT_FILE), receipts.encodeComponentReceiptV1(receipt));
  writeFileSync(join(work, "🛂️.descriptor.semio"), descriptor.pack);
  writeFileSync(join(work, "🔣️.json"), descriptor.json);
  writeFileSync(join(work, deployment.MODULE_BRIDGE_FILE), bridge.pluginComponentBridgeSource(base, bridge.monolithicComponentTable(parsed, base)));
  const owner = join(root, crate!, "../..");
  if (existsSync(join(owner, "🔣️.json"))) { writeFileSync(join(owner, "🔣️.json"), descriptor.json); writeFileSync(join(owner, "🛂️.descriptor.semio"), descriptor.pack); }
  own(work, deployment.componentModuleOwnerV1(crate));
  rmSync(output, { recursive: true, force: true });
  renameSync(work, output);
  console.log(`${pluginId} published in ${output}`);
}
