/** 🧪 Loopback-only shell override for a verified, unoptimized transpile stage. */
import { createHash } from "node:crypto";
import { createReadStream, appendFileSync } from "node:fs";
import { lstat, mkdir, readFile, readdir, readlink, stat, symlink, writeFile } from "node:fs/promises";
import { basename, isAbsolute, join, relative, resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { pathToFileURL } from "node:url";
import { stageKeyDigestV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts";
import { parseComponentSourcesV1, readComponentSourceVerdictV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { createPackedCoreLoaderV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/📥️loader/🟦️.ts";
import { PACKED_SITE_POLICY_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts";

const generated = join(import.meta.dir, "🗑️generated");
const candidateName = process.env.SEMIO_DIAGNOSTIC_CANDIDATE ?? "candidate-1226-menu-parity";
const runId = process.env.SEMIO_DIAGNOSTIC_SHELL_RUN;
const preparedRun = process.env.SEMIO_DIAGNOSTIC_PREPARED_RUN;
const expectedCore = process.env.SEMIO_DIAGNOSTIC_EXPECT_CORE_SHA256;
if (!/^candidate-1226-[a-z0-9][a-z0-9-]{0,40}$/.test(candidateName)) throw Error("invalid ticket shell candidate name");
const runName = /^[a-z0-9][a-z0-9-]{0,40}$/;
if (!preparedRun || !runName.test(preparedRun) || !expectedCore || !/^[a-f0-9]{64}$/.test(expectedCore) || !runId || !runName.test(runId)) {
  throw Error("unoptimized shell requires a prepared run, its expected SHA-256, and a shell run name");
}
const candidate = join(generated, candidateName);
const prepared = join(generated, "unoptimized-folder-diagnostic", preparedRun);
const output = join(generated, `packed-shell-unoptimized-${runId}`);
if (!(await lstat(candidate)).isDirectory()) throw Error("shell candidate must be a real ticket directory");
const existingOutput = await lstat(output).catch(error => { if (error.code !== "ENOENT") throw error; });
if (existingOutput !== undefined && !existingOutput.isDirectory()) throw Error("shell output must be a real ticket directory");
if (!(await lstat(prepared)).isDirectory()) throw Error("prepared shell input must be a real ticket directory");
const preparedProvenance = JSON.parse(await readFile(join(prepared, "unoptimized-provenance.json"), "utf8"));
const { model, stage, sourceRoot } = preparedProvenance;
if (![model, stage, sourceRoot].every(path => typeof path === "string" && isAbsolute(path))) throw Error("prepared shell input paths must be absolute");
const base = "semio_hub_remodel_component", modulePrefix = "🔌️plugin-modules/📸️remodel/", vendorPrefix = "🔌️plugin-modules/🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/";
const sha = (data: Uint8Array | string) => createHash("sha256").update(data).digest("hex");

async function observe(path: string) {
  const before = await stat(path), digest = createHash("sha256"); let bytes = 0;
  if (!before.isFile()) throw Error(`not a regular file: ${path}`);
  for await (const chunk of createReadStream(path)) { bytes += chunk.length; digest.update(chunk); }
  const after = await stat(path);
  if (before.ino !== after.ino || before.size !== after.size || before.mtimeMs !== after.mtimeMs || bytes !== after.size) throw Error(`file changed during check: ${path}`);
  return { path, sha256: digest.digest("hex"), bytes, ino: after.ino, mtimeMs: after.mtimeMs };
}
async function tree(root: string, prefix = ""): Promise<string[]> {
  const result: string[] = [];
  for (const entry of await readdir(join(root, prefix), { withFileTypes: true })) {
    if (!prefix && entry.name === ".git") continue;
    const name = prefix ? `${prefix}/${entry.name}` : entry.name, path = join(root, name);
    if (entry.isDirectory()) result.push(...await tree(root, name));
    else if (entry.isFile()) result.push(name);
    else throw Error(`unexpected non-file in diagnostic source: ${path}`);
  }
  return result.sort();
}

const receiptBytes = await readFile(join(model, "🧾️receipt.json")), receipt = JSON.parse(receiptBytes.toString("utf8"));
const sources = parseComponentSourcesV1(await readFile(join(model, "🧾️sources.json"), "utf8"));
const raw = await observe(join(model, "📦️component.wasm"));
if (receipt.pluginId !== "remodel" || receipt.profile !== "release" || receipt.wasmSha256 !== raw.sha256 || receipt.wasmBytes !== raw.bytes || sources.sourceTreeDigest !== receipt.sourceTreeDigest || readComponentSourceVerdictV1(model, sourceRoot).kind !== "current") throw Error("component model/source identity mismatch");
const descriptor = await readFile(join(model, "🛂️.descriptor.semio"));
if (sha(descriptor) !== receipt.semanticDescriptorSha256) throw Error("model descriptor does not match component receipt");
const materialization = join(sourceRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle");
const { finalizePluginDescriptor } = await import(pathToFileURL(join(materialization, "🛂️descriptor/🟦️.ts")).href);
if (!isDeepStrictEqual(JSON.parse(finalizePluginDescriptor(descriptor, "remodel").json), JSON.parse(await readFile(join(model, "🔣️.json"), "utf8")))) throw Error("model descriptor JSON disagrees with semantic descriptor");
const entryBytes = await readFile(join(stage, "🧾️entry.json")), entry = JSON.parse(entryBytes.toString("utf8"));
if (entry.version !== 1 || entry.key.stage !== "transpile" || entry.key.inputs.component !== raw.sha256 || entry.key.tools.base !== base || entry.digest !== basename(stage) || stageKeyDigestV1(entry.key) !== entry.digest) throw Error("unoptimized stage key mismatch");
const stageNames = (await tree(stage)).filter(name => name !== "🧾️entry.json");
if (new Set(entry.files.map((file: { path: string }) => file.path)).size !== entry.files.length || JSON.stringify(stageNames) !== JSON.stringify(entry.files.map((file: { path: string }) => file.path).sort())) throw Error("unoptimized stage inventory mismatch");
const stageRows = new Map<string, Awaited<ReturnType<typeof observe>>>();
for (const file of entry.files) { const row = await observe(join(stage, file.path)); if (row.sha256 !== file.sha256 || row.bytes !== file.bytes) throw Error(`unoptimized stage file mismatch: ${file.path}`); stageRows.set(file.path, row); }
if (stageRows.get(`${base}.core.wasm`)?.sha256 !== expectedCore) throw Error("unexpected primary unoptimized core");
if (preparedProvenance.optimized !== false || preparedProvenance.stageKey !== entry.digest || preparedProvenance.receiptSha256 !== sha(receiptBytes) || preparedProvenance.sourceRoot !== sourceRoot || preparedProvenance.sourceVerdict?.kind !== "current") throw Error("prepared bridge provenance mismatch");
const preparedModule = join(prepared, "modules", "📸️remodel"), preparedVendor = join(prepared, "modules", "🪞️vendor", "🤝️bytecode-alliance", "🪟️preview2-shim");
const preparedJs = await observe(join(preparedModule, `${base}.js`)), preparedBridge = await observe(join(preparedModule, "🌉️bridge.js"));
if (preparedJs.sha256 !== preparedProvenance.rewrittenModule.sha256 || preparedBridge.sha256 !== preparedProvenance.bridge.sha256 || sha(await readFile(join(preparedModule, "🧾️receipt.json"))) !== sha(receiptBytes)) throw Error("prepared bridge or module changed");
const { pluginComponentBridgeSource } = await import(pathToFileURL(join(materialization, "🏗️materialization/🌉️component-bridge-source/🟦️.ts")).href);
const { hostShimSource } = await import(pathToFileURL(join(materialization, "🏗️materialization/🪢️host-shim-source/🟦️.ts")).href);
const { rewritePreview2ShimImportSource } = await import(pathToFileURL(join(materialization, "🕸️imports/🟦️.ts")).href);
const { ensurePreview2ShimVendorAt, requirePreview2DependencyIdentityV1 } = await import(pathToFileURL(join(materialization, "🏗️materialization/🩹️preview2-shim-patches/🟦️.ts")).href);
const vendorRelative = relative(preparedModule, preparedVendor).replaceAll("\\", "/") + "/";
if (sha(pluginComponentBridgeSource(base)) !== preparedBridge.sha256 || sha(hostShimSource()) !== sha(await readFile(join(preparedModule, "🟨️.js"))) || sha(rewritePreview2ShimImportSource(await readFile(join(stage, `${base}.js`), "utf8"), vendorRelative)) !== preparedJs.sha256) throw Error("prepared bridge, host or import rewrite differs from captured sources");
await mkdir(output, { recursive: true });
const proofVendor = join(output, "vendor");
requirePreview2DependencyIdentityV1(sourceRoot, sourceRoot);
ensurePreview2ShimVendorAt(proofVendor, sourceRoot);
const preparedVendorFiles = await tree(preparedVendor), proofVendorFiles = await tree(proofVendor);
if (JSON.stringify(preparedVendorFiles) !== JSON.stringify(proofVendorFiles)) throw Error("preview2 vendor inventory differs");
for (const name of proofVendorFiles) if (sha(await readFile(join(preparedVendor, name))) !== sha(await readFile(join(proofVendor, name)))) throw Error(`preview2 vendor differs: ${name}`);
const packedOriginal = JSON.parse(await readFile(join(candidate, "🧾️packed.json"), "utf8"));
if (packedOriginal.schema !== PACKED_SITE_POLICY_V1.manifestSchema || !Array.isArray(packedOriginal.files)) throw Error("candidate packed manifest is invalid");
const removed = packedOriginal.files.filter((file: { path: string }) => file.path.startsWith(modulePrefix));
if (removed.length !== 1 || removed[0].path !== `${modulePrefix}${base}.core.wasm.gz.bin`) throw Error("unexpected candidate packed remodel inventory");
const manifest = { ...packedOriginal, files: packedOriginal.files.filter((file: { path: string }) => !file.path.startsWith(modulePrefix)) };
const manifestText = JSON.stringify(manifest) + "\n";
const previousFetch = globalThis.fetch;
try {
  globalThis.fetch = async () => new Response(manifestText, { headers: { "content-type": "application/json" } });
  const loader = createPackedCoreLoaderV1(PACKED_SITE_POLICY_V1);
  for (const name of [`${base}.core.wasm`, `${base}.core2.wasm`, `${base}.core3.wasm`]) {
    const result = await loader.load(`http://127.0.0.1:60356/${modulePrefix}${name}`, async () => { throw Error("unexpected packed entry"); });
    if (result !== null) throw Error("unoptimized core unexpectedly selected an old packed entry");
  }
  loader.close();
} finally { globalThis.fetch = previousFetch; }
const candidateRows = new Map<string, Awaited<ReturnType<typeof observe>>>();
for (const name of await tree(candidate)) candidateRows.set(name, await observe(join(candidate, name)));
const replacements = new Map<string, Awaited<ReturnType<typeof observe>>>();
for (const name of ["🌉️bridge.js", "🟨️.js", `${base}.js`]) replacements.set(modulePrefix + name, await observe(join(preparedModule, name)));
for (const name of ["🔣️.json", "🛂️.descriptor.semio", "🧾️receipt.json", "🧾️sources.json"]) replacements.set(modulePrefix + name, await observe(join(model, name)));
for (const name of [`${base}.core.wasm`, `${base}.core2.wasm`, `${base}.core3.wasm`]) replacements.set(modulePrefix + name, stageRows.get(name)!);
for (const name of proofVendorFiles) replacements.set(vendorPrefix + name, await observe(join(proofVendor, name)));
await mkdir(join(output, "published"), { recursive: true });
const published = join(output, "published", "📸️remodel");
try { await symlink(stage, published, "dir"); } catch (error) { if ((error as NodeJS.ErrnoException).code !== "EEXIST" || await readlink(published) !== stage) throw error; }
const publishedCore = await observe(join(published, `${base}.core.wasm`));
if (publishedCore.sha256 !== expectedCore || publishedCore.bytes !== stageRows.get(`${base}.core.wasm`)!.bytes) throw Error("journey published-core reference mismatch");
const candidateInventory = [...candidateRows].map(([path, row]) => ({ path, sha256: row.sha256, bytes: row.bytes }));
const provenance = { diagnostic: "packed-shell-unoptimized-override", optimized: false, candidate, candidateFiles: candidateInventory.length, candidateInventorySha256: sha(JSON.stringify(candidateInventory)), candidateInventory, model, componentSha256: raw.sha256, sourceRoot, sourceTreeDigest: sources.sourceTreeDigest, stage, stageKey: entry.digest, stageEntrySha256: sha(entryBytes), coreSha256: expectedCore, removedPackedEntries: removed.map((file: { path: string }) => file.path), diagnosticManifestSha256: sha(manifestText), replacements: [...replacements].map(([path, row]) => ({ path, source: row.path, sha256: row.sha256, bytes: row.bytes })), journeyPublished: join(output, "published"), noOptimizedReceipt: true };
await writeFile(join(output, "provenance.json"), JSON.stringify(provenance, null, 2) + "\n");
console.log(JSON.stringify({ diagnostic: provenance.diagnostic, candidateFiles: provenance.candidateFiles, candidateInventorySha256: provenance.candidateInventorySha256, coreSha256: expectedCore, replacements: replacements.size, published: provenance.journeyPublished, browserStarted: false }));
if (!process.argv.includes("--serve")) process.exit(0);

const port = Number(process.env.SEMIO_DIAGNOSTIC_PORT ?? 60356);
if (!Number.isInteger(port) || port < 1 || port > 65535) throw Error("invalid diagnostic port");
const log = join(output, "requests.jsonl");
const server = Bun.serve({ hostname: "127.0.0.1", port, idleTimeout: 255, async fetch(request) {
  const path = decodeURIComponent(new URL(request.url).pathname).replace(/^\/+/, "") || "index.html";
  const parts = path.split("/");
  if (parts.some(part => part === ".." || part === ".git") || isAbsolute(path)) return new Response("invalid path", { status: 400 });
  const headers = { "cache-control": "no-store", "x-semio-diagnostic": "unoptimized-transpile-stage" };
  if (path === "__semio_diagnostic__/provenance.json") return new Response(JSON.stringify(provenance), { headers: { ...headers, "content-type": "application/json" } });
  if (path === "🧾️packed.json") return new Response(manifestText, { headers: { ...headers, "content-type": "application/json" } });
  const forbidden = path === modulePrefix + "🧾️transpile.json" || (path.startsWith(modulePrefix + base + ".core") && !replacements.has(path));
  const row = forbidden ? undefined : replacements.get(path) ?? candidateRows.get(path);
  if (!row) { appendFileSync(log, JSON.stringify({ path, status: 404 }) + "\n"); return new Response("diagnostic resource unavailable", { status: 404, headers }); }
  const current = await stat(row.path).catch(() => undefined);
  if (!current || current.ino !== row.ino || current.size !== row.bytes || current.mtimeMs !== row.mtimeMs) return new Response("diagnostic source changed", { status: 409, headers });
  const type = path.endsWith(".wasm") ? "application/wasm" : path.endsWith(".js") || path.endsWith(".mjs") ? "text/javascript" : path.endsWith(".json") ? "application/json" : path.endsWith(".html") ? "text/html" : Bun.file(row.path).type || "application/octet-stream";
  appendFileSync(log, JSON.stringify({ path, status: 200, sha256: row.sha256, source: replacements.has(path) ? "override" : "candidate" }) + "\n");
  return new Response(Bun.file(row.path), { headers: { ...headers, "content-type": type } });
} });
console.log(`Diagnostic overlay listening at ${server.url.href}`);
