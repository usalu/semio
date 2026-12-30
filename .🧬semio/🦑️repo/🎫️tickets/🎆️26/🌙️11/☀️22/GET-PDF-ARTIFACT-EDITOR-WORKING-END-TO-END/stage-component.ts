import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, relative, sep } from "node:path";
import { nativeTranspile, provenanceOf, publishModule, requireProfile, sha256 } from "../../../🌙️12/☀️23/NOTE-INFINITE-CANVAS-PRODUCTION-READY/🐍️stage-note-component.ts";

/** 📦️ Stages one linked component as its plugin's browser module by the note session's post-link route, the descriptor read from the module's own
 * `describe()` (the native emitter is older than the current icon names). A package that a variant declares as its `prototypeComponent` is published
 * under the production owner and writes no committed descriptor pair; the module it replaces is kept once under `🗑️generated`.
 * Usage from the workspace root, `repo tools exec --light bun -- <this file> …`:
 * `stage <package> <capture.json> [--plan] [--diagnostic] [--exact]` (`--plan` stops before transpiling) · `linked <package> <capture.json> <copy.wasm>`.
 * @see ./WAVE-3/slim/REPORT.md */

const root = process.cwd(), os = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules"), plugin = join(os, "🔌️plugin");
const bundle = join(plugin, "🌐️browser-bundle"), materialization = join(bundle, "🏗️materialization"), generated = join(import.meta.dir, "🗑️generated");
const receipts = await import(join(plugin, "🖨️describe/🏷️component-receipt/🟦️.ts"));
const sourcesApi = await import(join(plugin, "🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts"));
const { componentStageTargetV1, settleComponentDescriptorV1 } = await import(join(plugin, "🖨️describe/🧩️component-stage/🟦️.ts"));
const { parseDevContribution } = await import(join(os, "🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts"));

const [command, packageName, capturePath, copy] = process.argv.slice(2) as [string, string, string, string?];
if (!["stage", "linked"].includes(command) || !packageName || !capturePath) throw new Error("usage: stage-component.ts stage <package> <capture.json> [--plan] | linked <package> <capture.json> <copy.wasm>");
const base = packageName.replaceAll("-", "_");

function linked() {
  const capture = JSON.parse(readFileSync(capturePath, "utf8"));
  if (capture.schema !== "semio.cargo.capture/v1" || capture.exit.status !== 0 || !capture.receipt) throw new Error(`no successful cargo capture with a provenance receipt at ${capturePath}`);
  const bytes = readFileSync(capture.receipt.path);
  if (sha256(bytes) !== capture.receipt.sha256) throw new Error("cargo provenance receipt differs from the digest the capture names");
  const { observed, provenance } = provenanceOf(bytes.toString("utf8"));
  const unit = observed.units.find((row: any) => row.message.target?.name === base && row.message.target.crate_types.includes("cdylib"));
  const artifact = unit?.artifacts.find((row: any) => row.path.endsWith(`${base}.wasm`));
  const wasm = [artifact?.stagedPath, artifact?.path, capturePath.replace(/\.json$/u, ".wasm")].find((path: string | undefined) => path && existsSync(path) && sha256(readFileSync(path)) === artifact.sha256);
  if (!wasm) throw new Error(`the capture lists no surviving ${base}.wasm`);
  return { wasm, observed, provenance, manifest: String(unit.message.manifest_path) };
}

/** 🧪️ The declaration that substitutes this package in a variant, if a variant declares one. */
function prototypeOf() {
  const declared = parseDevContribution(JSON.parse(readFileSync(join(root, "✏️s/🧑‍💻dev/🎭️variants/📘️stdio-pdf/🧬️schema/🔣️.json"), "utf8"))).prototypeComponent;
  return declared?.alternatePackage === packageName ? declared : undefined;
}

/** 🪞️ Runs the module's own `describe()` in Node from a scratch assembly of the transpiled files beside the vendor directory. */
async function moduleDescribe(transpiled: string, modulesRoot: string, work: string): Promise<Uint8Array> {
  const { hostShimSource } = await import(join(materialization, "🪢️host-shim-source/🟦️.ts"));
  const { PLUGIN_HOST_SHIM_FILE } = await import(join(materialization, "🧾️contract/🟦️.ts"));
  const { rewritePreview2ShimImports } = await import(join(materialization, "🟦️.ts"));
  const { PREVIEW2_VENDOR_RELATIVE } = await import(join(bundle, "🕸️imports/🟦️.ts"));
  const { PLUGIN_DESCRIPTOR_PROBE_SOURCE } = await import(join(bundle, "🛂️descriptor/🟦️.ts"));
  const scratch = join(work, "probe"), entry = join(scratch, `${base}.js`);
  cpSync(transpiled, scratch, { recursive: true });
  writeFileSync(join(scratch, PLUGIN_HOST_SHIM_FILE), hostShimSource());
  rewritePreview2ShimImports(entry, join(modulesRoot, PREVIEW2_VENDOR_RELATIVE));
  writeFileSync(entry, readFileSync(entry, "utf8").replace(/(["'])(?:\.\.\/)+(🪞️vendor\/)/gu, (_match, quote: string, rest: string) => `${quote}${relative(scratch, modulesRoot).split(sep).join("/")}/${rest}`));
  const probe = Bun.spawnSync(["node", "--experimental-wasm-jspi", "--input-type=module", "--eval", PLUGIN_DESCRIPTOR_PROBE_SOURCE, entry], { cwd: root, stdout: "pipe", stderr: "pipe", maxBuffer: 64 * 1024 * 1024 });
  if (probe.exitCode !== 0) throw new Error(`module describe() probe failed (${probe.exitCode}): ${probe.stderr.toString().slice(-4000)}`);
  return Buffer.from(probe.stdout.toString().trim(), "base64");
}

async function stage(invocation: any): Promise<void> {
  const { scriptCompilerAdmissionControlV1 } = await import(join(root, "🧰️framework/🔨️modules/🏃️process/🏗️build/🎟️capacity/🎫️lease/🟦️.ts"));
  const publicationControl = scriptCompilerAdmissionControlV1(invocation, "pdf-component-stage", 0);
  const { builtPluginModulesRootIn } = await import(join(os, "🧑‍💻dev/♻️activation/🟦️.ts"));
  const { verifySemanticDescriptorPairBytesV1 } = await import(join(plugin, "📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts"));
  const { PREVIEW2_VENDOR_RELATIVE } = await import(join(bundle, "🕸️imports/🟦️.ts"));
  const profile = "prototype" as const, { wasm: source, observed, provenance, manifest } = linked();
  requireProfile(observed.args, profile);
  const prototype = prototypeOf(), target = componentStageTargetV1(root, prototype ? join(root, prototype.manifest) : manifest, prototype);
  const owner = prototype ? componentStageTargetV1(root, join(root, "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/📦️packages/🦀️rust/Cargo.toml")).cratePath : target.cratePath;
  const publishedModules = builtPluginModulesRootIn(root, profile);
  const diagnostic = process.argv.includes("--diagnostic");
  if (diagnostic && !prototype) throw new Error("diagnostic staging requires a prototype component");
  const modulesRoot = diagnostic ? join(generated, "diagnostic-modules") : publishedModules;
  const availableVendor = join(publishedModules, PREVIEW2_VENDOR_RELATIVE);
  const vendor = join(modulesRoot, PREVIEW2_VENDOR_RELATIVE), transpiler = nativeTranspile(profile);
  const bytes = readFileSync(source), maximum = receipts.COMPONENT_PROFILE_POLICIES[profile].maximumBytes;
  const sourceDrift = () => [...provenance.sources].filter(([path, recorded]) => sourcesApi.liveSourceSha256V1(root, path) !== recorded).map(([path]) => path);
  const exact = process.argv.includes("--exact");
  const drift = sourceDrift();
  console.log(`package ${packageName}${prototype ? " (prototype component)" : ""}: ${bytes.byteLength} bytes\nmodule ${join(modulesRoot, target.directoryName!)}, owner ${owner}\ntranspiler ${transpiler}\npreview2 vendor ${existsSync(availableVendor) ? "present" : "MISSING, mount the products image"}\nsources changed since the link: ${drift.length} ${drift.slice(0, 5).join(", ")}`);
  const { stripWasmDebugSectionsV1 } = await import(join(materialization, "🪶️strip-debug/🟦️.ts"));
  const delivered = stripWasmDebugSectionsV1(bytes, true);
  console.log(`${delivered.byteLength} bytes without debug sections and symbol names`);
  if (delivered.byteLength > maximum) throw new Error(`component is over the ${profile} bound ${maximum}`);
  if (exact && drift.length) throw new Error("Component capture has source drift");
  if (process.argv.includes("--plan")) return;
  if (diagnostic && !existsSync(vendor)) {
    mkdirSync(modulesRoot, { recursive: true });
    cpSync(availableVendor, vendor, { recursive: true });
  }
  const commands = await import(join(materialization, "🚀️commands/🟦️.ts"));
  const { transpilePluginComponentModulesAsync } = await import(join(materialization, "🟦️.ts"));
  const { finalizePluginDescriptor } = await import(join(bundle, "🛂️descriptor/🟦️.ts"));
  const { fileDigest } = await import(join(bundle, "📦️distribution/📋️inventory/🟦️.ts"));
  const { stageCacheV1 } = await import(join(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts"));
  const control = { signal: new AbortController().signal, remainingMilliseconds: () => null, publish: () => {}, yieldContinuation: async () => {} };
  mkdirSync(generated, { recursive: true });
  const work = mkdtempSync(join(generated, "stage-component-"));
  try {
    const wasm = join(work, `${base}.wasm`);
    writeFileSync(wasm, delivered);
    console.log("transpile");
    const environment = { ...process.env, SEMIO_NATIVE_TRANSPILE_BIN: transpiler };
    const deliveredSha256 = sha256(delivered), identity = { rawBytes: delivered.byteLength, rawSha256: deliveredSha256, strippedSha256: deliveredSha256 };
    const materializer = await Promise.all(["🟦️.ts", "🧬️jco-module-rewrites/🟦️.ts", "🧾️contract/🟦️.ts", "🦀️native-transpile/🟦️.ts"].map(name => fileDigest(join(materialization, name))));
    const key = commands.transpileStageRequestV1(identity.strippedSha256, sha256(materializer.join("\n")), base, await fileDigest(transpiler));
    const cache = stageCacheV1(join(work, "cache")), transpiled = join(work, "transpiled");
    const result = await cache.run(key, transpiled, (directory: string) => transpilePluginComponentModulesAsync(wasm, directory, base, { repoRoot: root, mode: profile, preview2VendorDir: vendor, environment }), control.signal);
    const observation = await commands.verifiedStageV1(key, result, transpiled, control.signal);
    console.log("describe");
    const described = finalizePluginDescriptor(await moduleDescribe(transpiled, modulesRoot, work), target.pluginId);
    const jsonBytes = Buffer.from(described.json), pair = verifySemanticDescriptorPairBytesV1(jsonBytes, described.pack);
    const apps = JSON.parse(described.json).manifest.apps.map((app: { id: string }) => app.id);
    if (pair.pluginId !== target.pluginId || pair.packageId !== target.packageId || pair.role !== target.role) throw new Error(`the component describes ${pair.pluginId} (${pair.packageId}, ${pair.role})`);
    if (prototype && JSON.stringify(apps) !== JSON.stringify(prototype.apps)) throw new Error(`the component serves ${apps.join(", ")}, the variant declares ${prototype.apps.join(", ")}`);
    if (exact && sourceDrift().length) throw new Error("Component sources changed during staging");
    const live = join(modulesRoot, target.directoryName!), backup = join(generated, `replaced-module-${target.pluginId}`);
    if (!diagnostic && existsSync(live) && !existsSync(backup)) cpSync(live, backup, { recursive: true });
    console.log("publish");
    const receipt = await publishModule(publicationControl, { modulesRoot, target: { ...target, cratePath: owner }, profile, wasmSha256: identity.rawSha256, wasmBytes: identity.rawBytes, strippedSha256: identity.strippedSha256, transpiled, observation, optimized: null, semanticSha256: pair.semanticSha256, toolchain: receipts.rustToolchainIdentityV1(root), provenance });
    if (!prototype) settleComponentDescriptorV1(root, target, { profile, directory: work, wasm, receipt: join(work, receipts.COMPONENT_RECEIPT_FILE) }, { jsonBytes, packBytes: described.pack }, "write");
    console.log(`apps ${apps.join(", ")}\nreceipt ${JSON.stringify(receipt)}\nsources ${JSON.stringify(sourcesApi.readComponentSourceVerdictV1(live, root)).slice(0, 600)}`);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

if (command === "stage") {
  const { receiveOrOpenScriptProcessInvocationV1 } = await import(join(root, "🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts"));
  await receiveOrOpenScriptProcessInvocationV1(process.env, "ticket:pdf-component-stage", stage);
}
else if (copy) cpSync(linked().wasm, copy);
else throw new Error("linked needs a copy path");
