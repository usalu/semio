/** 🧪 Checks one sealed component and transpile stage before running the ticket folder probe. */
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { copyFile, mkdir, readFile, readdir, stat, writeFile } from "node:fs/promises";
import { basename, isAbsolute, join, relative, resolve } from "node:path";
import captures from "./folder-captures.json";
import { stageKeyDigestV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts";
import { parseComponentSourcesV1, readComponentSourceVerdictV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { pathToFileURL } from "node:url";

const modelOverride = process.env.SEMIO_DIAGNOSTIC_MODEL_DIR;
const stageOverride = process.env.SEMIO_DIAGNOSTIC_STAGE_DIR;
const sourceOverride = process.env.SEMIO_DIAGNOSTIC_SOURCE_ROOT;
const expectedCore = process.env.SEMIO_DIAGNOSTIC_EXPECT_CORE_SHA256;
const runId = process.env.SEMIO_DIAGNOSTIC_RUN_ID;
if (runId && !/^[a-z0-9][a-z0-9-]{0,40}$/u.test(runId)) throw Error("invalid diagnostic run ID");
if (modelOverride !== undefined || stageOverride !== undefined || expectedCore !== undefined) {
  if (!modelOverride || !stageOverride || !sourceOverride || !expectedCore || !runId || ![modelOverride, stageOverride, sourceOverride].every(isAbsolute) || !/^[a-f0-9]{64}$/u.test(expectedCore)) {
    throw Error("stage selection requires absolute model, stage and source paths, an expected core SHA-256, and a distinct run ID");
  }
}
const model = resolve(modelOverride ?? "/Volumes/SemioBuild/state/b/p/m/browser/release/component-models/2a22530248ad6c5b0f5132f8/4bb48aa0e902fe66a396886d");
const stage = resolve(stageOverride ?? "/Volumes/SemioBuild/state/b/r/m/components/stages/transpile/9f9e2b2573f8eedc0a1df6fe108b59f260a34c9191eeeb7ce31aea5938544f6e");
const diagnosticRoot = join(import.meta.dir, "🗑️generated", "unoptimized-folder-diagnostic", runId ?? "");
const captureId = process.env.SEMIO_DIAGNOSTIC_CAPTURE_ID;
const capture = captures.find(({ id }) => id === captureId);
if (captureId && !capture) throw Error(`unknown diagnostic capture: ${captureId}`);
const continuous = process.env.SEMIO_FOLDER_DRAIN_MODE === "continuous";
const generated = process.env.SEMIO_FOLDER_BUNDLE_ONLY === "1" ? join(diagnosticRoot, "bundle-verification") : capture ? join(diagnosticRoot, capture.id + (continuous ? "-continuous" : "")) : continuous ? join(diagnosticRoot, "continuous") : diagnosticRoot;
const modules = join(generated, "modules"), component = join(modules, "📸️remodel"), vendor = join(modules, "🪞️vendor", "🤝️bytecode-alliance", "🪟️preview2-shim");
const base = "semio_hub_remodel_component";
const hash = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");

async function digestFile(path: string) {
  const before = await stat(path), digest = createHash("sha256"); let bytes = 0;
  for await (const chunk of createReadStream(path)) { digest.update(chunk); bytes += chunk.length; }
  const after = await stat(path);
  if (!before.isFile() || before.ino !== after.ino || before.size !== after.size || before.mtimeMs !== after.mtimeMs || bytes !== after.size) throw Error(`changed while hashing: ${path}`);
  return { sha256: digest.digest("hex"), bytes };
}
async function inventory(directory: string): Promise<string[]> {
  const names: string[] = [];
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) names.push(...await inventory(path));
    else if (entry.isFile() && path !== join(stage, "🧾️entry.json")) names.push(relative(stage, path).replaceAll("\\", "/"));
    else if (!entry.isFile()) throw Error(`unexpected cache entry: ${path}`);
  }
  return names;
}

const receiptBytes = await readFile(join(model, "🧾️receipt.json"));
const receipt = JSON.parse(receiptBytes.toString("utf8"));
const sources = parseComponentSourcesV1(await readFile(join(model, "🧾️sources.json"), "utf8"));
const raw = await digestFile(join(model, "📦️component.wasm"));
if (receipt.schema !== "semio.plugin.component-receipt/v1" || receipt.pluginId !== "remodel" || receipt.profile !== "release" || receipt.wasmSha256 !== raw.sha256 || receipt.wasmBytes !== raw.bytes || receipt.sourceTreeDigest !== sources.sourceTreeDigest) throw Error("sealed component/source identity mismatch");
const sourceRoot = resolve(sourceOverride ?? "/Users/ueli/.rb/o/34f9/c/96f2f8b5bdf3");
const sourceVerdict = readComponentSourceVerdictV1(model, sourceRoot);
if (sourceVerdict.kind !== "current") throw Error("selected source tree does not match model: " + JSON.stringify(sourceVerdict));
const materialization = join(sourceRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization");
const { pluginComponentBridgeSource } = await import(pathToFileURL(join(materialization, "🌉️component-bridge-source/🟦️.ts")).href);
const { hostShimSource } = await import(pathToFileURL(join(materialization, "🪢️host-shim-source/🟦️.ts")).href);
const { rewritePreview2ShimImports } = await import(pathToFileURL(join(materialization, "🟦️.ts")).href);
const { ensurePreview2ShimVendorAt, requirePreview2DependencyIdentityV1 } = await import(pathToFileURL(join(materialization, "🩹️preview2-shim-patches/🟦️.ts")).href);
const entryBytes = await readFile(join(stage, "🧾️entry.json"));
const entry = JSON.parse(entryBytes.toString("utf8"));
if (entry.version !== 1 || entry.key.stage !== "transpile" || entry.key.inputs.component !== raw.sha256 || entry.digest !== basename(stage) || stageKeyDigestV1(entry.key) !== entry.digest || entry.key.tools.base !== base) throw Error("transpile key does not identify this model");
const declared = entry.files.map((file: { path: string }) => file.path).sort();
const observed = (await inventory(stage)).sort();
if (new Set(declared).size !== declared.length || JSON.stringify(declared) !== JSON.stringify(observed)) throw Error("transpile cache inventory mismatch");
for (const file of entry.files) {
  if (file.path.startsWith("/") || file.path.split("/").some((part: string) => part === ".." || part === "")) throw Error("unsafe stage path");
  const actual = await digestFile(join(stage, file.path));
  if (actual.sha256 !== file.sha256 || actual.bytes !== file.bytes) throw Error(`transpile cache hash mismatch: ${file.path}`);
}
const cores = entry.files.filter((file: { path: string }) => /^semio_hub_remodel_component\.core\d*\.wasm$/u.test(file.path));
const primary = cores.find((file: { path: string }) => file.path === `${base}.core.wasm`);
if (cores.length !== 3 || !primary) throw Error("unexpected core inventory");
if (expectedCore !== undefined && primary.sha256 !== expectedCore) throw Error("transpile primary core differs from expected SHA-256");
await mkdir(component, { recursive: true });
requirePreview2DependencyIdentityV1(sourceRoot, sourceRoot);
ensurePreview2ShimVendorAt(vendor, sourceRoot);
const modulePath = join(component, `${base}.js`);
await copyFile(join(stage, `${base}.js`), modulePath);
rewritePreview2ShimImports(modulePath, vendor);
await writeFile(join(component, "🌉️bridge.js"), pluginComponentBridgeSource(base));
await writeFile(join(component, "🟨️.js"), hostShimSource());
await writeFile(join(component, "🧾️receipt.json"), receiptBytes);
if (capture) {
  const archive = join(import.meta.dir, "🗑️generated", "release-1226", capture.archive);
  process.env.SEMIO_FOLDER_FRONTIER_ARCHIVE = archive;
  process.env.SEMIO_FOLDER_FRONTIER_DOCUMENT = capture.document;
}
const archivePath = process.env.SEMIO_FOLDER_FRONTIER_ARCHIVE;
const frontier = archivePath ? { path: archivePath, document: process.env.SEMIO_FOLDER_FRONTIER_DOCUMENT ?? null, ...(await digestFile(archivePath)) } : null;
if (capture && (frontier?.sha256 !== capture.sha256 || frontier?.bytes !== capture.bytes)) throw Error(`capture identity mismatch for ${capture.id}`);
const provenance = { diagnostic: "unoptimized-transpile-stage", optimized: false, model, stage, receiptSha256: hash(receiptBytes), component: raw, sourceTreeDigest: sources.sourceTreeDigest, sourceRows: sources.rows.length, sourceRoot: sourceRoot ?? null, sourceVerdict: sourceVerdict ?? "not-compared-to-live-tree", stageKey: entry.digest, stageEntrySha256: hash(entryBytes), stageFiles: entry.files, rewrittenModule: await digestFile(modulePath), bridge: await digestFile(join(component, "🌉️bridge.js")), frontier };
await writeFile(join(generated, "unoptimized-provenance.json"), JSON.stringify(provenance, null, 2) + "\n");
console.log(JSON.stringify({ diagnostic: provenance.diagnostic, component: raw, sourceTreeDigest: provenance.sourceTreeDigest, sourceVerdict: provenance.sourceVerdict, stageKey: entry.digest, coreFiles: cores, generated }));
if (!process.argv.includes("--prepare")) {
  if (process.env.SEMIO_FOLDER_EXPECT_SOURCE_ROOT || process.env.SEMIO_FOLDER_CANDIDATE_DIR) throw Error("conflicting folder probe source override");
  process.env.SEMIO_FOLDER_MATERIALIZED_MODULES = modules;
  process.env.SEMIO_FOLDER_SOURCE_ROOT = sourceRoot;
  process.env.SEMIO_FOLDER_UNOPTIMIZED_STAGE = stage;
  process.env.SEMIO_FOLDER_DIAGNOSTIC_VERIFIED = "1";
  process.env.SEMIO_FOLDER_REPORT_DIR = generated;
  process.env.SEMIO_FOLDER_CANDIDATE_SHA256 = primary.sha256;
  await import("./folder-guest-probe.ts");
}
