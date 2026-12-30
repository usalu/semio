/** 🏗️ Materializes and assembles the authored Norms release inputs. */
import { execFileSync, spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { open } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve, sep } from "node:path";
import { APP_CHANNEL_VERSION } from "../../🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts";
import { builtPluginModulesRootIn } from "../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/♻️activation/🟦️.ts";
import { componentModuleOwnerV1, MODULE_BRIDGE_FILE, MODULE_SHARD_DIRECTORY } from "../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { finalizePluginDescriptor, PLUGIN_DESCRIPTOR_PROBE_SOURCE } from "../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🛂️descriptor/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE } from "../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";
import { monolithicComponentTable, pluginComponentBridgeSource } from "../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";
import { PLUGIN_HOST_SHIM_FILE, SHARD_WORKER_FILE } from "../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts";
import { hostShimSource } from "../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts";
import { shardWorkerSource } from "../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";
import { ensurePreview2ShimVendorAt } from "../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🩹️preview2-shim-patches/🟦️.ts";
import { rewritePreview2ShimImports, transpilePluginComponentModulesAsync } from "../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🟦️.ts";
import { optimizePluginCoreModuleAsync, pluginCoreModuleFilesV1, pluginCoreUsesOptimizerV1 } from "../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪶️wasm-opt/🟦️.ts";
import { repositoryLeaseDirectoryV1 } from "../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { assembleNormsSite, normsSiteModules, verifyNormsModuleRoot } from "./🔨️modules/📦️assembly/🟦️.ts";
import { NORMS_NPM_NOTICES_FILE, NORMS_RELEASE_STAMP_FILE, requireNormsReleaseStampV1 } from "./🔨️modules/📦️assembly/🔏️stamp/🟦️.ts";
import { normsReleaseFontSourcesV1 } from "./🔨️modules/📦️assembly/🔤️fonts/🟦️.ts";
import { requireNormsSiteV1 } from "./🔨️modules/🔍️site-check/🟦️.ts";
import { NORMS_COPIED_NPM_PACKAGES, normsCrateNotices, normsFontNotices, normsNpmNotices, requireNormsNpmNoticesV1, writeNormsNotices, type NormsNotice } from "./🔨️modules/⚖️licences/🟦️.ts";
import type { ScriptInvocation } from "../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

const site = import.meta.dirname, workspace = resolve(site, "../.."), out = resolve(workspace, process.env.SEMIO_NORMS_OUTPUT_ROOT ?? ".out/norms"), bundle = join(out, "bundle");
const bundled = join(out, "bundled-modules.json");
const releaseBundleOwner = "norms:site";
type NormsComponent = Readonly<{ pluginId: string; cratePath: string; packageName: string; directory: string }>;

/** 🗂️ Every file below `directory` as a sorted `/` path, the ownership marker excluded. */
function files(directory: string): string[] {
  return readdirSync(directory, { recursive: true, withFileTypes: true }).filter((entry) => entry.isFile() && entry.name !== ".semio-artifact.json").map((entry) => relative(directory, join(entry.parentPath, entry.name)).split(sep).join("/")).sort();
}

/** 🪪️ Writes the ownership marker the distribution copier admits a directory by. */
function own(directory: string, owner: string): void {
  writeFileSync(join(directory, ".semio-artifact.json"), JSON.stringify({ version: 1, owner, files: files(directory) }));
}

/** 🧬️ Materializes one linked component: transpile, optional optimization, host shim, bridge and the descriptor its own `describe()` answers, refused on a foreign app channel. */
async function materialize(cores: string, component: NormsComponent, modules: string): Promise<void> {
  const base = component.packageName.replaceAll("-", "_"), input = join(cores, `${base}.wasm`);
  if (!existsSync(input)) throw new Error(`${component.pluginId}: no linked core ${input}`);
  const file = await open(input, "r"), header = Buffer.alloc(8);
  try {
    const { bytesRead } = await file.read(header, 0, header.length, 0);
    if (bytesRead !== header.length || header.toString("hex") !== "0061736d0d000100") throw new Error(`${input} is not a WebAssembly component; link it for wasm32-wasip2 with --crate-type cdylib`);
  } finally { await file.close(); }
  const vendor = join(modules, PREVIEW2_VENDOR_RELATIVE), work = join(modules, `🚧️${component.pluginId}`), context = { repoRoot: workspace, mode: "release" as const, preview2VendorDir: vendor, environment: process.env };
  rmSync(work, { recursive: true, force: true });
  mkdirSync(work, { recursive: true });
  console.log(`${component.pluginId}: transpiling ${statSync(input).size} bytes`);
  await transpilePluginComponentModulesAsync(input, work, base, context);
  for (const name of pluginCoreModuleFilesV1(work, base)) {
    const core = join(work, name);
    if (process.env.SEMIO_WASM_OPT === "0" || !pluginCoreUsesOptimizerV1(statSync(core).size)) { console.log(`${name}: ${statSync(core).size} bytes, not optimized`); continue; }
    console.log(`${name}: optimizing ${statSync(core).size} bytes`);
    await optimizePluginCoreModuleAsync(core, `${core}.opt`, context);
    renameSync(`${core}.opt`, core);
    console.log(`${name}: ${statSync(core).size} bytes`);
  }
  writeFileSync(join(work, PLUGIN_HOST_SHIM_FILE), hostShimSource());
  rewritePreview2ShimImports(join(work, `${base}.js`), vendor);
  const answer = execFileSync("node", ["--experimental-wasm-jspi", "--input-type=module", "--eval", PLUGIN_DESCRIPTOR_PROBE_SOURCE, join(work, `${base}.js`)], { cwd: workspace, encoding: "utf8", maxBuffer: 16 * 1024 * 1024 });
  const descriptor = finalizePluginDescriptor(Buffer.from(answer.trim(), "base64"), component.pluginId), parsed = JSON.parse(descriptor.json);
  const channel = parsed.executionProtocol?.appChannelVersion;
  if (channel !== APP_CHANNEL_VERSION) throw new Error(`${component.pluginId}: the core speaks app channel ${channel}, this tree speaks ${APP_CHANNEL_VERSION}; link the core from the sources of this tree's state`);
  writeFileSync(join(work, "🛂️.descriptor.semio"), descriptor.pack);
  writeFileSync(join(work, "🔣️.json"), descriptor.json);
  writeFileSync(join(work, MODULE_BRIDGE_FILE), pluginComponentBridgeSource(base, monolithicComponentTable(parsed, base)));
  const crate = resolve(workspace, component.cratePath, "../..");
  copyFileSync(join(work, "🔣️.json"), join(crate, "🔣️.json"));
  copyFileSync(join(work, "🛂️.descriptor.semio"), join(crate, "🛂️.descriptor.semio"));
  const output = join(modules, component.directory);
  rmSync(output, { recursive: true, force: true });
  mkdirSync(modules, { recursive: true });
  renameSync(work, output);
  own(output, componentModuleOwnerV1(component.cratePath));
}

/** 🧰️ The browser support every module shares: the preview2 shims and the shard worker. */
function support(modules: string): void {
  const vendor = join(modules, PREVIEW2_VENDOR_RELATIVE), shard = join(modules, MODULE_SHARD_DIRECTORY);
  ensurePreview2ShimVendorAt(vendor, workspace);
  own(vendor, "browser-support:preview2");
  mkdirSync(shard, { recursive: true });
  writeFileSync(join(shard, SHARD_WORKER_FILE), shardWorkerSource());
  own(shard, "browser-support:shard");
}

/** 🧾️ Gathers and writes the third-party notices of the site just assembled. Cores are linked from the workspace named by
 * `SEMIO_NORMS_CORE_WORKSPACE`; `CARGO` names the cargo to ask. */
function notices(output: string, packages: string[], npmNotices = normsNpmNotices(JSON.parse(readFileSync(bundled, "utf8")), NORMS_COPIED_NPM_PACKAGES.map(name => join(workspace, "node_modules", name))), sourceRoot = workspace, rustNotices?: readonly NormsNotice[]): void {
  const cargo = process.env.CARGO ?? "cargo", framework = join(sourceRoot, "🧰️framework");
  const metadata = (directory: string, target: string) => JSON.parse(execFileSync(cargo, ["metadata", "--format-version", "1", "--offline", "--locked", "--filter-platform", target], { cwd: directory, encoding: "utf8", maxBuffer: 256 * 1024 * 1024 }));
  const unmanagedRustNotices = (): readonly NormsNotice[] => {
    const toolchain = join(execFileSync(process.env.RUSTC ?? "rustc", ["--print", "sysroot"], { encoding: "utf8" }).trim(), "share/doc/rust/licenses");
    const standard: NormsNotice = { group: "Rust", name: "Rust standard library", version: "", licence: "MIT OR Apache-2.0", texts: ["MIT.txt", "Apache-2.0.txt"].filter((file) => existsSync(join(toolchain, file))).map((file) => ({ file, text: readFileSync(join(toolchain, file), "utf8") })) };
    return [
      ...normsCrateNotices(metadata((sourceRoot === workspace ? process.env.SEMIO_NORMS_CORE_WORKSPACE : undefined) ?? join(sourceRoot, "🌎️hub"), "wasm32-wasip2"), packages),
      ...normsCrateNotices(metadata(framework, "wasm32-unknown-unknown"), ["semio-framework-surface-component", "semio-framework-editor-component", "semio-framework-canvas-font-assets"]),
      ...normsCrateNotices(metadata(join(framework, "🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧩️component/📦️packages/🦀️rust"), "wasm32-unknown-unknown"), ["semio-os-node-graph-component"]),
      standard,
    ];
  };
  const icons: NormsNotice = { group: "asset", name: "Lucide icons (many interface icons were derived from them)", version: "", licence: "ISC", texts: [], remark: "https://github.com/lucide-icons/lucide" };
  const fonts = join(framework, "🔨️modules/📚️compiler/🌍️world/🔤️fonts");
  const result = writeNormsNotices(output, [
    ...npmNotices,
    ...(rustNotices ?? unmanagedRustNotices()),
    ...normsFontNotices(files(output).filter((file) => /\.(?:ttf|otf|woff2?)$/u.test(file)).map((file) => join(output, file)), [{ family: /^Noto (?:Color )?Emoji/u, file: join(fonts, "NotoOFL.txt") }, { family: /^Libertinus/u, file: join(fonts, "LibertinusOFL.txt") }]),
    icons,
  ]);
  copyFileSync(join(sourceRoot, "LICENSE.md"), join(output, "LICENSE.txt"));
  console.log(`licences.txt: ${result.withoutText.length} without a text`);
  for (const line of result.withoutText) console.log(`  without a text: ${line}`);
  for (const line of result.flagged) console.log(`  flagged ${line}`);
}

export async function runNormsRelease(command: string | undefined, cores: string | undefined, published: string, original?: ScriptInvocation): Promise<void> {
  if (original !== undefined && !["build-release-components", "verify-release-catalog", "bundle-release", "assemble-release"].includes(command ?? "")) throw Error("Exact Norms release stage required");
  if (command === "build-release-components" || command === "verify-release-catalog" || command === "bundle-release" || command === "assemble-release") {
    const optionalCut = command === "build-release-components";
    if (cores === undefined ? !optionalCut : !/^[a-f0-9]{64}$/u.test(cores) || original === undefined && process.argv.length !== 4) throw Error(`Usage: ${command} ${optionalCut ? "[source-cut-digest]" : "<source-cut-digest>"}`);
    if (original !== undefined) {
      const { readOwnedBuildInvocationV1 } = await import("../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts");
      const caller = readOwnedBuildInvocationV1(workspace, original, ["dev", "norms-release", command, ...(cores === undefined ? [] : [cores])]);
      if (caller.buildMode !== "release") throw Error("Exact Norms release Original required");
    }
    const [{ receiveScriptProcessInvocation }, { scriptCompilerAdmissionControlV1 }, { withNormsReleaseCatalogV1 }] = await Promise.all([
      import("../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),
      import("../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts"),
      import("./📇️catalog/📤️publication/🟦️.ts"),
    ]);
    const execute = async (invocation: ScriptInvocation) => {
      const control = scriptCompilerAdmissionControlV1(invocation, `norms:${command}`, 0);
      let digest = cores;
      if (command === "build-release-components") {
        const { buildNormsReleaseComponentsV1 } = await import("./📇️catalog/🔧️producer/🟦️.ts");
        digest = await buildNormsReleaseComponentsV1(workspace, invocation, control, digest);
      }
      if (digest === undefined) throw Error("A Norms release source cut is required");
      if (command === "assemble-release") {
        const [{ artifactsStorageSchema }, { viteStorageLayoutV1 }, { frameworkOsViteArtifactInputsV1 }, { playScopeTargets }, { playRuntimeAssetSources }, { readArtifactBytesV1 }] = await Promise.all([
          import("../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts"),
          import("../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎮️playground/🟦️.ts"),
          import("../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts"),
          import("../🎡️play/🔨️modules/🧩️runtime/🟦️.ts"),
          import("../🎡️play/🔨️modules/🧩️runtime/📦️assets/🟦️.ts"),
          import("../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts"),
        ]);
        const [{ runtimeAssetStageTrees }, { verifyNormsCanvasTreeBytesV1 }, { withNormsReleaseSourceV1 }, { withPreparedRetainedFontClaimV1, withRetainedFontArtifactReaderV1 }] = await Promise.all([
          import("../../🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🟦️.ts"),
          import("./🔨️modules/🖼️canvas-verification/🟦️.ts"),
          import("./📇️catalog/📸️source/🟦️.ts"),
          import("../../🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🔤️fonts/📸️prepared/🟦️.ts"),
        ]);
        const policy = artifactsStorageSchema.definitions.Protocol.const;
        let bundleRoot = "", productsRoot = "";
        const source = await withNormsReleaseSourceV1(workspace, digest, control.signal, async cut => ({ sourceRoot: cut.root, sourceDigest: cut.digest }));
        console.log("Preparing the retained Norms font pack");
        await withPreparedRetainedFontClaimV1(workspace, invocation, source, control, (claim, phase) =>
          withRetainedFontArtifactReaderV1(claim, invocation, phase, font =>
            withNormsReleaseCatalogV1(workspace, invocation, font.control, source.sourceDigest, async (catalog, recheck, held) => {
              const canvasTrees = runtimeAssetStageTrees(productsRoot, "release").filter(tree => tree.files.length);
              await catalog.requireSourceFiles([...new Set(canvasTrees.flatMap(tree => tree.files.map(file => file.source)))]);
              await verifyNormsCanvasTreeBytesV1(catalog.sourceRoot, canvasTrees, held.artifacts, catalog.signal);
              const json = async (name: string): Promise<unknown> => JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(await readArtifactBytesV1(join(bundleRoot, name), policy.maximumManifestBytes, catalog.signal)));
              requireNormsReleaseStampV1(await json(NORMS_RELEASE_STAMP_FILE), catalog);
              const npmNotices = requireNormsNpmNoticesV1(await json(NORMS_NPM_NOTICES_FILE));
              const targets = playScopeTargets("standards", catalog.projection.playgrounds);
              const sources = normsReleaseFontSourcesV1(playRuntimeAssetSources(workspace, "release", "built", targets, catalog.moduleRoot, catalog.projection), font);
              const modules = normsSiteModules(catalog.projection.entries.map(entry => ({ pluginId: entry.pluginId, directory: entry.directoryName, owner: componentModuleOwnerV1(entry.cratePath) })), sources);
              const { collectNormsReleaseNoticesV1 } = await import("./🔨️modules/⚖️licences/🦀️cargo/🟦️.ts");
              const packages = catalog.projection.entries.map(entry => entry.packageName);
              const rustNotices = await collectNormsReleaseNoticesV1(workspace, catalog.sourceRoot, packages, invocation, font.control);
              await assembleNormsSite(bundleRoot, published, sources, modules, { leaseDirectory: repositoryLeaseDirectoryV1(workspace), signal: catalog.signal, progress: file => console.log(file), finalize: async candidate => {
                for (const name of [NORMS_RELEASE_STAMP_FILE, NORMS_NPM_NOTICES_FILE, ".semio-artifact.json"]) rmSync(join(candidate, name), { force: true });
                notices(candidate, packages, npmNotices, catalog.sourceRoot, rustNotices);
                requireNormsSiteV1(candidate);
                await font.recheck();
                await recheck();
              } });
              console.log(`publishable: ${published}`);
            }, ({ moduleRoot, productsRoot: root }) => {
              productsRoot = root;
              bundleRoot = viteStorageLayoutV1(root, "release", releaseBundleOwner).output;
              const request = (path: string, owner: string) => ({ version: 1 as const, path, owner, maximumBytes: policy.maximumOutputBytes, maximumFiles: policy.maximumFiles });
              const assets = frameworkOsViteArtifactInputsV1(root, { mode: "release", renderer: "react", command: "build", engines: "none" }).filter(row => row.owner.startsWith("canvas:"));
              return [request(bundleRoot, releaseBundleOwner), request(join(moduleRoot, PREVIEW2_VENDOR_RELATIVE), "browser-support:preview2"), request(join(moduleRoot, MODULE_SHARD_DIRECTORY), "browser-support:shard"), ...assets];
            })));
        return;
      }
      const catalog = await withNormsReleaseCatalogV1(workspace, invocation, control, digest, async held => {
        if (command === "bundle-release") {
          const { requireNormsRendererRoutingV1 } = await import("./🔨️modules/🕸️renderer-routing/🟦️.ts");
          await requireNormsRendererRoutingV1(workspace, invocation, held);
        }
        return { sourceCutDigest: held.sourceCutDigest, catalogOutputsDigest: held.catalogOutputsDigest, browserOutputsDigest: held.browserOutputsDigest, projection: held.projection, sourceRoot: held.sourceRoot };
      });
      if (command === "verify-release-catalog" || command === "build-release-components") {
        console.log(JSON.stringify({ sourceCutDigest: catalog.sourceCutDigest, catalogOutputsDigest: catalog.catalogOutputsDigest, components: catalog.projection.entries.length, playgrounds: catalog.projection.playgrounds.length }));
        return;
      }
      const [{ buildViteArtifact }, { repositoryCachePartitionRootDataV1 }, { withPreparedRetainedRendererClaimV1 }, { buildRetainedReleaseRendererEnginesV1, retainedRendererViteInputsV1 }] = await Promise.all([
        import("../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎮️playground/🟦️.ts"),
        import("../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts"),
        import("../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️release/🟦️.ts"),
        import("../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/🟦️.ts"),
      ]);
      mkdirSync(out, { recursive: true });
      const scratch = mkdtempSync(join(out, ".nc-"));
      try {
        const input = join(scratch, "catalog.json"), products = repositoryCachePartitionRootDataV1(workspace, "products");
        writeFileSync(input, `${JSON.stringify(catalog.projection)}\n`, { flag: "wx", mode: 0o400 });
        console.log("Preparing the retained Norms renderer engines");
        const rendererInputs = await withPreparedRetainedRendererClaimV1(workspace, invocation, { sourceRoot: catalog.sourceRoot, sourceDigest: catalog.sourceCutDigest }, control, async (claim, phase) => {
          const capture = await buildRetainedReleaseRendererEnginesV1(workspace, invocation, phase, claim);
          return retainedRendererViteInputsV1(capture, workspace, invocation, phase, products);
        });
        const output = await buildViteArtifact({ invocation, control, workspace, sourceCut: catalog.sourceCutDigest, root: site, config: join(site, "🏗️builder/🌐️vite/🟦️.ts"), configLoader: "native", owner: releaseBundleOwner, mode: "release", ...rendererInputs, signal: control.signal, environment: { SEMIO_BUILD_MODE: "release", SEMIO_NORMS_CATALOG_INPUT: input, SEMIO_NORMS_SOURCE_CUT: catalog.sourceCutDigest, SEMIO_NORMS_CATALOG_DIGEST: catalog.catalogOutputsDigest, SEMIO_NORMS_BROWSER_DIGEST: catalog.browserOutputsDigest } });
        console.log(`Bundled Norms release: ${output}`);
      } finally { rmSync(scratch, { recursive: true, force: true }); }
    };
    if (original === undefined) await receiveScriptProcessInvocation(process.env, execute);
    else await execute(original);
    return;
  }
  const { PLAYGROUND_BUILD_TARGETS } = await import("../../✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🎮️playgrounds/🟦️.ts");
  const only = process.env.SEMIO_NORMS_ONLY?.split(",").filter(Boolean);
  const rows = PLAYGROUND_BUILD_TARGETS.filter(row => row.pluginId.startsWith("norm-") && (!only?.length || only.includes(row.pluginId)));
  const components: NormsComponent[] = [...new Map(rows.map(row => [row.pluginId, row.cratePath]))].map(([pluginId, cratePath]) => {
    const manifest = readFileSync(join(workspace, cratePath, "Cargo.toml"), "utf8");
    const packageName = /^name\s*=\s*"([^"]+)"/mu.exec(manifest)?.[1];
    const directory = /^deployment-directory\s*=\s*"([^"]+)"/mu.exec(manifest)?.[1];
    if (!packageName || !directory) throw Error(`${pluginId}: the workspace package and deployment directory are required`);
    return { pluginId, cratePath, packageName, directory };
  });
  const packages = components.map(component => component.packageName);
  if (command === "modules") {
    if (!cores) throw new Error("Usage: modules <folder with linked cores>");
    const modules = builtPluginModulesRootIn(workspace, "release");
    support(modules);
    for (const component of components) await materialize(resolve(cores), component, modules);
    return;
  }
  if (command === "bundle") {
    const vite = join(dirname(createRequire(join(workspace, "package.json")).resolve("vite/package.json")), "bin/vite.js");
    mkdirSync(out, { recursive: true });
    rmSync(bundled, { force: true });
    const result = spawnSync(process.execPath, [vite, "build", "--config", join(site, "🏗️builder/🌐️vite/🟦️.ts"), "--configLoader", "native", "--outDir", bundle, "--emptyOutDir", "--mode", "release"], { cwd: site, stdio: "inherit", env: { ...process.env, SEMIO_BUILD_MODE: "release", SEMIO_NORMS_MODULES: bundled, ...(only?.length ? { SEMIO_NORMS_SCOPE: rows.map((row) => row.variant).join(",") } : {}) } });
    if (result.status !== 0) throw new Error(`vite build failed (${result.status ?? result.signal})`);
    return;
  }
  if (command === "assemble") {
    const { playScopeTargets } = await import("../🎡️play/🔨️modules/🧩️runtime/🟦️.ts");
    const { playRuntimeAssetSources } = await import("../🎡️play/🔨️modules/🧩️runtime/📦️assets/🟦️.ts");
    const targets = playScopeTargets(rows.map((row) => row.variant).join(","), rows);
    const selectedRoot = process.env.SEMIO_NORMS_MODULE_ROOT;
    if (selectedRoot !== undefined) {
      console.log(`Verifying managed browser modules: ${selectedRoot}`);
      await verifyNormsModuleRoot(selectedRoot, components.map((component) => ({ ...component, owner: componentModuleOwnerV1(component.cratePath) })));
    }
    const sources = playRuntimeAssetSources(workspace, "release", "built", targets, selectedRoot);
    const modules = normsSiteModules(components.map((component) => ({ ...component, owner: componentModuleOwnerV1(component.cratePath) })), sources);
    await assembleNormsSite(bundle, published, sources, modules, { leaseDirectory: repositoryLeaseDirectoryV1(workspace), progress: (file) => console.log(file), finalize: (candidate) => { notices(candidate, packages); requireNormsSiteV1(candidate); } });
    return;
  }
  if (command === "notices") {
    notices(published, packages);
    return;
  }
  throw new Error("Usage: modules <folder> | bundle | assemble | notices | check | accept | build-release-components [source-cut-digest] | verify-release-catalog <source-cut-digest> | bundle-release <source-cut-digest> | assemble-release <source-cut-digest>");
}

