/** 🧪 Runs the ticket-only mounted folder event probe against the existing browser materialization. */
import { mkdir, readdir, readFile, writeFile } from "node:fs/promises";
import { createReadStream } from "node:fs";
import { createHash } from "node:crypto";
import { createGunzip } from "node:zlib";
import { homedir } from "node:os";
import { basename, isAbsolute, join, relative, resolve, sep } from "node:path";
import { Readable } from "node:stream";

const root = process.env.SEMIO_FOLDER_REPORT_DIR ?? join(import.meta.dir, "🗑️generated", "browser-materialization");
await mkdir(root, { recursive: true });
const pages = process.env.SEMIO_FOLDER_CANDIDATE_DIR ?? join(import.meta.dir, "🗑️generated", "candidate-1226-design-sources-omitted");
const materializedModules = process.env.SEMIO_FOLDER_MATERIALIZED_MODULES;
const unoptimizedStage = process.env.SEMIO_FOLDER_UNOPTIMIZED_STAGE;
if (unoptimizedStage && (!materializedModules || process.env.SEMIO_FOLDER_DIAGNOSTIC_VERIFIED !== "1")) throw Error("unoptimized input requires the checked diagnostic wrapper");
if (materializedModules && process.env.SEMIO_FOLDER_CANDIDATE_DIR) throw Error("choose one materialization source");
const expectedSourceRoot = process.env.SEMIO_FOLDER_EXPECT_SOURCE_ROOT;
if (expectedSourceRoot && !materializedModules) throw Error("source verification requires the native materialization");
const verifyOnly = process.env.SEMIO_FOLDER_VERIFY_ONLY === "1";
if (verifyOnly && (!expectedSourceRoot || unoptimizedStage || process.env.SEMIO_FOLDER_BUNDLE_ONLY === "1")) throw Error("receipt verification requires exact optimized native materialization");
const frontierArchive = process.env.SEMIO_FOLDER_FRONTIER_ARCHIVE;
const frontierDocument = process.env.SEMIO_FOLDER_FRONTIER_DOCUMENT;
const timingEnabled = process.env.SEMIO_FOLDER_HOST_TIMING === "1";
const newAbi = process.env.SEMIO_FOLDER_NEW_ABI === "1", initializerDiagnostics = process.env.SEMIO_ARCHIVE_INITIALIZER_DIAGNOSTICS === "1";
const drainMode = process.env.SEMIO_FOLDER_DRAIN_MODE ?? "interleaved";
if (drainMode !== "interleaved" && drainMode !== "continuous") throw Error("invalid folder drain mode");
const timeoutMs = Number(process.env.SEMIO_FOLDER_TIMEOUT_MS ?? 90_000);
if (!Number.isSafeInteger(timeoutMs) || timeoutMs < 1_000 || timeoutMs > 1_800_000) throw Error("invalid folder probe timeout");
if (frontierArchive && !frontierDocument) throw Error("supply the captured archive's document identity");
const candidate = materializedModules ?? join(pages, "🔌️plugin-modules");
const moduleDir = join(candidate, "📸️remodel");
const vendorDir = join(candidate, "🪞️vendor", "🤝️bytecode-alliance", "🪟️preview2-shim");
const sourceOverride = process.env.SEMIO_FOLDER_SOURCE_ROOT;
if (sourceOverride && expectedSourceRoot && resolve(sourceOverride) !== resolve(expectedSourceRoot)) throw Error("folder probe source differs from the verified component source");
const sourceRoot = expectedSourceRoot ?? sourceOverride;
const workspace = resolve(import.meta.dir, "../../../../../../.."), pinned = process.env.SEMIO_PLAYGROUND_COPY ?? join(homedir(), ".rb", "pg");
const probeEntry = join(import.meta.dir, "folder-guest-web.ts"), timingEntry = join(import.meta.dir, "restore-host-timing.ts"), adapterEntry = join(import.meta.dir, "folder-guest-new-abi.ts"), loaded = new Set<string>();
const inside = (root: string, file: string) => { const part = relative(root, file); return part !== "" && part.split(sep)[0] !== ".." && !isAbsolute(part); };
async function buildProbe() {
  const bundle = await Bun.build({ entrypoints: [probeEntry], target: "browser", format: "esm", define: { "import.meta.vitest": "undefined" }, plugins: [{ name: "captured-source", setup(builder) {
    builder.onResolve({ filter: /🧪️tests\//u }, ({ path }) => ({ path, external: true }));
    builder.onLoad({ filter: /folder-guest-web\.ts$/u }, async ({ path }) => {
      if (!newAbi || path !== probeEntry) return;
      const original = await readFile(path, "utf8");
      const start = original.indexOf('  const guest = await createActorApi("folder-wire-ticket-probe"');
      const endMarker = '  }, async (url: string) => WebAssembly.compileStreaming(fetch(url)));';
      const end = original.indexOf(endMarker, start);
      if (start < 0 || end < 0 || original.indexOf(endMarker, end + endMarker.length) >= 0) throw Error("folder guest activation anchor drifted");
      const wireImport = 'import { decodeFolderArchiveLoadReplyV1, encodeDocumentArchiveBytes, encodeFolderArchiveLoadRequestV1, folderArchiveLoadOperationV1, type AppCommandValue, type FolderArchiveLoadRequestV1 } from "@semio-tech/framework/wire-contracts";';
      const folderImport = 'import { decodeFolderArchiveLoadReplyV1, encodeFolderArchiveLoadRequestV1, folderArchiveLoadOperationV1, type FolderArchiveLoadRequestV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress/📥️folder-load/🟦️.ts";\nimport { encodeDocumentArchiveBytes, type AppCommandValue } from "@semio-tech/framework/wire-contracts";';
      if (original.split(wireImport).length !== 2) throw Error("folder guest wire anchor drifted");
      loaded.add(path);
      const transformed = original.slice(0, start) + '  const guest = await activateFolderGuest(createActorApi, owner, admission, returned, held);' + original.slice(end + endMarker.length);
      return { contents: 'import { activateFolderGuest } from "./folder-guest-new-abi.ts";\n' + transformed.replace(wireImport, folderImport), loader: "ts" };
    });

    if (!sourceRoot) return;
    builder.onResolve({ filter: /^@semio-tech\//u }, ({ path }) => {
      const found = Bun.resolveSync(path, sourceRoot);
      const base = inside(pinned, found) ? pinned : inside(workspace, found) ? workspace : undefined;
      if (base) return { path: join(sourceRoot, relative(base, found)) };
      if (!inside(sourceRoot, found)) throw Error(`framework dependency is not in the captured source: ${path} -> ${found}`);
      return { path: found };
    });
    builder.onResolve({ filter: /^\.\./u }, ({ path, resolveDir }) => {
      if (resolveDir !== import.meta.dir) return;
      const found = resolve(resolveDir, path);
      if (inside(workspace, found) && !inside(import.meta.dir, found)) return { path: join(sourceRoot, relative(workspace, found)) };
    });
    builder.onLoad({ filter: /.*/u }, ({ path }) => {
      if (path !== probeEntry && path !== timingEntry && !(newAbi && path === adapterEntry) && !inside(sourceRoot, path)) throw Error(`unexpected source outside the captured diagnostic tree: ${path}`);
      loaded.add(path);
    });
  } }] });
  if (!bundle.success || bundle.outputs.length !== 1) throw Error("folder guest probe bundle failed");
  const source = await bundle.outputs[0].text();
  if (sourceRoot) {
    const inputs = await Promise.all([...loaded].sort().map(async path => ({ path, sha256: createHash("sha256").update(await readFile(path)).digest("hex") })));
    await writeFile(join(root, "folder-bundle-inputs.json"), JSON.stringify({ sourceRoot, bundleSha256: createHash("sha256").update(source).digest("hex"), inputs }, null, 2) + "\n");
  }
  return source;
}
if (process.env.SEMIO_FOLDER_BUNDLE_ONLY === "1") {
  const source = await buildProbe();
  console.log(JSON.stringify({ ok: true, sourceRoot, inputs: loaded.size, bytes: source.length, browserStarted: false }));
  process.exit(0);
}
const files = new Map<string, string>();
for (const [prefix, directory] of [["/module", moduleDir], ["/🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim", vendorDir]] as const) for (const name of await readdir(directory)) if (/\.(?:m?js|json|wasm(?:\.gz\.bin)?)$/u.test(name)) files.set(prefix + "/" + name, join(directory, name));
if (unoptimizedStage) for (const name of await readdir(unoptimizedStage)) if (/^semio_hub_remodel_component\.core\d*\.wasm$/u.test(name)) files.set("/module/" + name, join(unoptimizedStage, name));
const rawCore = [...files].find(([url]) => /_component\.core\.wasm(?:\.gz\.bin)?$/u.test(url));
const manifestFile = Bun.file(join(pages, "🧾️packed.json"));
const manifest = !materializedModules && await manifestFile.exists() ? await manifestFile.json() : undefined;
const packedCore = manifest?.files?.find(({ path }) => path.startsWith("🔌️plugin-modules/📸️remodel/") && path.endsWith("_component.core.wasm.gz.bin"));
const core = rawCore?.[0] ?? (packedCore && "/module/" + basename(packedCore.path));
if (!core || !files.has("/module/🌉️bridge.js")) throw Error("candidate browser materialization is unavailable");
const parts: readonly string[] = rawCore ? [rawCore[1]] : packedCore.parts.map(({ path }) => join(pages, path));
async function* readCore() {
  for (const part of parts) yield* createReadStream(part);
}
const hash = createHash("sha256"); let size = 0;
const coreStream = Readable.from(readCore());
for await (const chunk of core.endsWith(".gz.bin") ? coreStream.pipe(createGunzip()) : coreStream) { hash.update(chunk); size += chunk.length; }
const digest = hash.digest("hex");
const expectedHash = process.env.SEMIO_FOLDER_CANDIDATE_SHA256 ?? (verifyOnly ? undefined : "edbddf0e81285d41cbae052e3880a3e1cdafe4e1ab81b9577676c258db98b6ea");
if ((expectedHash !== undefined && digest !== expectedHash) || size === 0 || (packedCore && (digest !== packedCore.sha256 || size !== packedCore.bytes))) throw Error("candidate core identity mismatch");
if (materializedModules && !unoptimizedStage) {
  const receipt = await readFile(join(moduleDir, "🧾️receipt.json"));
  const component = JSON.parse(receipt.toString("utf8"));
  const transpile = JSON.parse(await readFile(join(moduleDir, "🧾️transpile.json"), "utf8"));
  if (component.pluginId !== "remodel" || component.profile !== "release" || transpile.profile !== "release" ||
      transpile.componentReceiptSha256 !== createHash("sha256").update(receipt).digest("hex") ||
      transpile.rawComponentSha256 !== component.wasmSha256) throw Error("materialized release component receipt mismatch");
  const optimized: { core: string; observation: { files: { sha256: string; bytes: number }[] } }[] = transpile.optimized;
  const coreFiles = [...files].filter(([url]) => /_component\.core\d*\.wasm$/u.test(url));
  if (optimized.length !== coreFiles.length) throw Error("materialized core inventory mismatch");
  for (const [url, path] of coreFiles) {
    const observed = optimized.find(({ core }) => core === basename(url))?.observation.files;
    const bytes = url === core ? undefined : await readFile(path);
    const actualDigest = bytes ? createHash("sha256").update(bytes).digest("hex") : digest;
    if (observed?.length !== 1 || observed[0].sha256 !== actualDigest || observed[0].bytes !== (bytes?.length ?? size)) {
      throw Error(`materialized core receipt mismatch for ${url}`);
    }
  }
  if (expectedSourceRoot) {
    const { readComponentSourceVerdictV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts");
    const verdict = readComponentSourceVerdictV1(moduleDir, expectedSourceRoot);
    if (verdict.kind !== "current") throw Error("materialized source identity mismatch: " + JSON.stringify(verdict));
  }
}
if (verifyOnly) {
  const provenance = JSON.stringify({ coreSha256: digest, bytes: size, sourceRoot: expectedSourceRoot, optimized: true });
  await writeFile(join(root, "folder-release-provenance.json"), provenance + "\n");
  console.log(provenance);
  process.exit(0);
}
const source = await buildProbe();
const { chromium } = await import("playwright");
const missing: string[] = [];
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
  const path = decodeURIComponent(new URL(request.url).pathname);
  if (path === "/") return new Response("<title>Folder guest probe</title>", { headers: { "content-type": "text/html" } });
  if (path === "/probe.js") return new Response(source, { headers: { "content-type": "text/javascript" } });
  if (path === "/frontier-archive" && frontierArchive && frontierDocument) return new Response(Bun.file(frontierArchive), { headers: { "content-type": "application/octet-stream", "semio-folder-document": frontierDocument } });
  if (path === "/large-archive") return new Response(Bun.file(join(import.meta.dir, "🗑️generated", "release-1226", "archive-probe", "remodeling-20261226T160350Z.semio-archive")), { headers: { "content-type": "application/octet-stream" } });
  if (path === "/small-archive") return new Response(Bun.file(join(import.meta.dir, "🗑️generated", "release-1226", "current-folder-control", "current-three-photos.semio-archive")), { headers: { "content-type": "application/octet-stream" } });
  if (path === core && !rawCore) return new Response(Readable.toWeb(Readable.from(readCore())) as ReadableStream<Uint8Array>, { headers: { "content-type": "application/wasm", "content-encoding": "gzip" } });
  const file = files.get(path);
  if (!file) missing.push(path);
  return file ? new Response(Bun.file(file), { headers: { "content-type": /\.wasm(?:\.gz\.bin)?$/u.test(path) ? "application/wasm" : path.endsWith(".json") ? "application/json" : "text/javascript", ...(path.endsWith(".wasm.gz.bin") ? { "content-encoding": "gzip" } : {}) } }) : new Response("not found", { status: 404 });
} });
let browser;
let deadline: ReturnType<typeof setTimeout> | undefined;
let readCurrent: (() => Promise<unknown>) | undefined;
let readTiming: (() => Promise<unknown>) | undefined;
const errors: string[] = [], milestones: Record<string, unknown> = {}, recent: unknown[] = [], initializerTrace: string[] = [];
try {
  browser = await chromium.launch({ channel: "chrome", headless: true, timeout: 8000 });
  const page = await browser.newPage();
  readCurrent = () => Promise.race([page.evaluate(() => (globalThis as typeof globalThis & { __folderProbeCurrent?: unknown }).__folderProbeCurrent ?? null), new Promise(resolve => setTimeout(() => resolve(null), 1000))]);
  if (timingEnabled) readTiming = () => Promise.race([page.evaluate(() => { const host = globalThis as typeof globalThis & { __folderProbeTiming?: () => unknown; __folderProbeArchiveDigest?: string }; return { schema: "semio.ticket.restore-host-timing/v1", archiveSha256: host.__folderProbeArchiveDigest ?? null, intervals: host.__folderProbeTiming?.() ?? [] }; }), new Promise(resolve => setTimeout(() => resolve(null), 1000))]);
  page.on("console", message => {
    const text = message.text(), prefix = "[folder-probe] ";
    if (initializerDiagnostics && text.includes("SEMIO_ARCHIVE_INITIALIZER_DIAG ")) { initializerTrace.push(text.slice(0, 2048)); if (initializerTrace.length > 128) initializerTrace.shift(); }
    if (!text.startsWith(prefix)) return;
    try { const event = JSON.parse(text.slice(prefix.length)); if (typeof event.phase === "string") milestones[event.phase] = event; recent.push(event); if (recent.length > 128) recent.shift(); }
    catch { errors.push("malformed folder probe progress event"); }
  });
  page.on("pageerror", error => errors.push(error.message));
  await page.goto(server.url.href, { timeout: 8000 });
  const result = await Promise.race([
    page.evaluate(async ({ mode, timing, initializer }) => { if (initializer) { const cli = await import(location.origin + "/🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/cli.js"); if (typeof cli._setEnv !== "function") throw Error("Preview2 environment setter unavailable"); cli._setEnv({ SEMIO_ARCHIVE_INITIALIZER_DIAGNOSTICS: "1" }); } return (await import(location.origin + "/probe.js")).run("/module/🌉️bridge.js", mode, timing); }, { mode: drainMode, timing: timingEnabled, initializer: initializerDiagnostics }),
    new Promise<never>((_, reject) => { deadline = setTimeout(() => reject(Error(`mounted archive probe exceeded ${timeoutMs} ms`)), timeoutMs); }),
  ]);
  const current = await readCurrent().catch(() => null);
  const report = { ...result, core, sha256: digest, drainMode, errors, ...(newAbi ? { bridgeAbi: "acquisition" } : {}), ...(initializerDiagnostics ? { initializerTrace } : {}), progress: { current, milestones, recent }, ...(timingEnabled ? { hostTiming: await readTiming?.().catch(() => null) } : {}), ...(unoptimizedStage ? { diagnostic: "unoptimized-transpile-stage", provenance: JSON.parse(await readFile(join(root, "unoptimized-provenance.json"), "utf8")) } : {}) };
  await writeFile(join(root, (frontierArchive ? "folder-frontier-probe" : "folder-guest-probe") + (drainMode === "continuous" ? "-continuous" : "") + (timingEnabled ? "-timing" : "") + (newAbi ? "-new-abi" : "") + (initializerDiagnostics ? "-initializer" : "") + ".json"), JSON.stringify(report, null, 2) + "\n");
  console.log(JSON.stringify(report));
  if (process.env.SEMIO_FOLDER_EXPECT_FRONTIER_READY === "1" && (!result.ok || errors.length)) process.exitCode = 1;
} catch (error) {
  const current = await readCurrent?.().catch(() => null);
  await writeFile(join(root, (frontierArchive ? "folder-frontier-probe" : "folder-guest-probe") + (drainMode === "continuous" ? "-continuous" : "") + (timingEnabled ? "-timing" : "") + (newAbi ? "-new-abi" : "") + (initializerDiagnostics ? "-initializer" : "") + ".json"), JSON.stringify({ ok: false, core, sha256: digest, drainMode, missing, errors, ...(newAbi ? { bridgeAbi: "acquisition" } : {}), ...(initializerDiagnostics ? { initializerTrace } : {}), ...(timingEnabled ? { hostTiming: await readTiming?.().catch(() => null) } : {}), error: String(error), stack: error instanceof Error ? error.stack : undefined, progress: { current, milestones, recent }, ...(unoptimizedStage ? { diagnostic: "unoptimized-transpile-stage", provenance: JSON.parse(await readFile(join(root, "unoptimized-provenance.json"), "utf8")) } : {}) }, null, 2) + "\n");
  throw error;
} finally {
  clearTimeout(deadline);
  await browser?.close();
  await server.stop(true);
}
