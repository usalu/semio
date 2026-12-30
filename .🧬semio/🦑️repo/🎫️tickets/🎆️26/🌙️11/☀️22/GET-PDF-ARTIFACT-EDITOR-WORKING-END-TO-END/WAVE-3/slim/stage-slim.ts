import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { nativeTranspile, provenanceOf, publishModule, requireProfile, sha256 } from "../../../../../🌙️12/☀️23/NOTE-INFINITE-CANVAS-PRODUCTION-READY/🐍️stage-note-component.ts";

/** 📦️ Stages the slim PDF component of `build-slim.sh` as the `stdio-pdf` browser module, with the post-link functions of the repository
 * in the order of the note session's staging script; the crate is the `prototypeComponent` of the `stdio-pdf` variant and no committed
 * descriptor pair is written. The module it replaces is kept once in `🗑️generated/aggregate-stdio-pdf-module`. `linked <capture> <copy>`
 * only copies the linked wasm of a capture.
 * Usage from the workspace root: `repo tools exec --light bun -- <this file> stage <capture.json>`.
 * @see ./REPORT.md */

const root = process.cwd(), os = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules"), plugin = join(os, "🔌️plugin");
const bundle = join(plugin, "🌐️browser-bundle"), materialization = join(bundle, "🏗️materialization"), generated = join(import.meta.dir, "../../🗑️generated");
const receipts = await import(join(plugin, "🖨️describe/🏷️component-receipt/🟦️.ts"));
const sourcesApi = await import(join(plugin, "🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts"));
const { componentStageTargetV1 } = await import(join(plugin, "🖨️describe/🧩️component-stage/🟦️.ts"));
const { parseDevContribution } = await import(join(os, "🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts"));

const prototype = parseDevContribution(JSON.parse(readFileSync(join(root, "✏️s/🧑‍💻dev/🎭️variants/📘️stdio-pdf/🧬️schema/🔣️.json"), "utf8"))).prototypeComponent!;
const base = prototype.alternatePackage.replaceAll("-", "_");
const [command, capturePath, copy] = process.argv.slice(2) as [string, string, string?];

function linked(): { wasm: string; observed: any; provenance: any } {
  const capture = JSON.parse(readFileSync(capturePath, "utf8"));
  if (capture.schema !== "semio.cargo.capture/v1" || capture.exit.status !== 0 || !capture.receipt) throw new Error(`no successful cargo capture with a provenance receipt at ${capturePath}`);
  const bytes = readFileSync(capture.receipt.path);
  if (sha256(bytes) !== capture.receipt.sha256) throw new Error("cargo provenance receipt differs from the digest the capture names");
  const { observed, provenance } = provenanceOf(bytes.toString("utf8"));
  const artifact = observed.units.filter((unit: any) => unit.message.target?.name === base && unit.message.target.crate_types.includes("cdylib")).flatMap((unit: any) => unit.artifacts).find((row: any) => row.path.endsWith(`${base}.wasm`));
  const wasm = [artifact?.stagedPath, artifact?.path].find((path: string | undefined) => path && existsSync(path));
  if (!wasm || sha256(readFileSync(wasm)) !== artifact.sha256) throw new Error(`the linked ${base}.wasm of this capture is gone or changed`);
  return { wasm, observed, provenance };
}

async function stage(): Promise<void> {
  const { builtPluginModulesRootIn } = await import(join(os, "🧑‍💻dev/♻️activation/🟦️.ts"));
  const { verifySemanticDescriptorPairBytesV1 } = await import(join(plugin, "📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts"));
  const commands = await import(join(materialization, "🚀️commands/🟦️.ts"));
  const { transpilePluginComponentModulesAsync } = await import(join(materialization, "🟦️.ts"));
  const { wasmTranspileInputIdentityV1 } = await import(join(materialization, "🪶️strip-debug/🟦️.ts"));
  const { PREVIEW2_VENDOR_RELATIVE } = await import(join(bundle, "🕸️imports/🟦️.ts"));
  const { fileDigest } = await import(join(bundle, "📦️distribution/📋️inventory/🟦️.ts"));
  const { stageCacheV1 } = await import(join(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts"));
  const profile = "prototype" as const, control = { signal: new AbortController().signal, remainingMilliseconds: () => null, publish: () => {}, yieldContinuation: async () => {} };
  const { wasm: source, observed, provenance } = linked();
  requireProfile(observed.args, profile);
  const target = componentStageTargetV1(root, join(root, prototype.manifest), prototype);
  const production = componentStageTargetV1(root, join(root, "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/📦️packages/🦀️rust/Cargo.toml"));
  mkdirSync(generated, { recursive: true });
  const work = mkdtempSync(join(generated, "stage-slim-"));
  try {
    const wasm = join(work, `${base}.wasm`);
    cpSync(source, wasm);
    const bytes = readFileSync(wasm), maximum = receipts.COMPONENT_PROFILE_POLICIES[profile].maximumBytes;
    if (bytes.byteLength > maximum) throw new Error(`component has ${bytes.byteLength} bytes, over the ${profile} bound ${maximum}`);
    console.log(`component: ${bytes.byteLength} bytes`);
    const modulesRoot = builtPluginModulesRootIn(root, profile);
    const emitter = process.env.SEMIO_DESCRIPTOR_EMITTER ?? join(modulesRoot, "../tools/descriptor-emitter", process.platform, "semio-plugin-describe");
    const described = join(work, "described");
    mkdirSync(described);
    const emit = Bun.spawnSync([emitter, "describe", wasm, "--out", described], { cwd: root, stdout: "inherit", stderr: "inherit" });
    if (emit.exitCode !== 0) throw new Error(`descriptor emitter failed (${emit.exitCode})`);
    const json = readFileSync(join(described, "🔣️.json")), pair = verifySemanticDescriptorPairBytesV1(json, readFileSync(join(described, "🛂️.descriptor.semio")));
    const apps = JSON.parse(json.toString("utf8")).manifest.apps.map((app: { id: string }) => app.id);
    if (pair.pluginId !== target.pluginId || pair.packageId !== target.packageId || JSON.stringify(apps) !== JSON.stringify(prototype.apps)) throw new Error(`the component describes ${pair.pluginId} with ${apps.join(", ")}`);
    const environment = { ...process.env, SEMIO_NATIVE_TRANSPILE_BIN: nativeTranspile(profile) };
    const identity = wasmTranspileInputIdentityV1(bytes);
    const materializer = await Promise.all(["🟦️.ts", "🧬️jco-module-rewrites/🟦️.ts", "🧾️contract/🟦️.ts", "🦀️native-transpile/🟦️.ts"].map(name => fileDigest(join(materialization, name))));
    const key = commands.transpileStageRequestV1(identity.strippedSha256, sha256(materializer.join("\n")), base, await fileDigest(environment.SEMIO_NATIVE_TRANSPILE_BIN));
    const cache = stageCacheV1(join(work, "cache")), transpiled = join(work, "transpiled");
    const result = await cache.run(key, transpiled, (directory: string) => transpilePluginComponentModulesAsync(wasm, directory, base, { repoRoot: root, mode: profile, preview2VendorDir: join(modulesRoot, PREVIEW2_VENDOR_RELATIVE), environment }), control.signal);
    const observation = await commands.verifiedStageV1(key, result, transpiled, control.signal);
    const live = join(modulesRoot, target.directoryName!), backup = join(generated, "aggregate-stdio-pdf-module");
    if (existsSync(live) && !existsSync(backup)) cpSync(live, backup, { recursive: true });
    const receipt = await publishModule({ modulesRoot, target: { ...target, cratePath: production.cratePath }, profile, wasmSha256: identity.rawSha256, wasmBytes: identity.rawBytes, strippedSha256: identity.strippedSha256, transpiled, observation, optimized: null, semanticSha256: pair.semanticSha256, toolchain: receipts.rustToolchainIdentityV1(root), provenance });
    console.log(`receipt ${JSON.stringify(receipt)}`);
    console.log(`sources ${JSON.stringify(sourcesApi.readComponentSourceVerdictV1(live, root)).slice(0, 600)} at ${live}`);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

if (command === "linked" && copy) cpSync(linked().wasm, copy);
else if (command === "stage") await stage();
else throw new Error("usage: stage-slim.ts stage <capture.json> | linked <capture.json> <copy>");
