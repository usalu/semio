/** 🧪 Setup and optional exact-source Bun guest probe; no production receipt is minted. */
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { mkdir, readFile, stat, writeFile } from "node:fs/promises";
import { basename, isAbsolute, join, relative, resolve, sep } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const ticket = import.meta.dir;
const run = process.env.SEMIO_DIAGNOSTIC_PREPARED_RUN;
const expectedComponent = process.env.SEMIO_DIAGNOSTIC_EXPECT_COMPONENT_SHA256;
const expectedCore = process.env.SEMIO_DIAGNOSTIC_EXPECT_CORE_SHA256;
const sha256 = /^[a-f0-9]{64}$/u;
if (!run || !/^[a-z0-9][a-z0-9-]{0,40}$/u.test(run) || !expectedComponent || !sha256.test(expectedComponent) || !expectedCore || !sha256.test(expectedCore)) {
  throw Error("supply the checked preparation run and exact component and primary core SHA-256 values");
}
const generated = join(ticket, "🗑️generated", "unoptimized-folder-diagnostic", run);
const provenance = JSON.parse(await readFile(join(generated, "unoptimized-provenance.json"), "utf8"));
if (provenance.diagnostic !== "unoptimized-transpile-stage" || provenance.optimized !== false || provenance.sourceVerdict?.kind !== "current" || !isAbsolute(provenance.sourceRoot) || !isAbsolute(provenance.stage)) throw Error("checked diagnostic provenance required");
const sourceRoot: string = provenance.sourceRoot, stage: string = provenance.stage;
const workspace = resolve(ticket, "../../../../../../.."), pinned = process.env.SEMIO_PLAYGROUND_COPY ?? join(process.env.HOME ?? "", ".rb", "rc-bdc1");
const moduleDir = join(generated, "modules", "📸️remodel"), base = "semio_hub_remodel_component";
const bridge = join(moduleDir, "🌉️bridge.js"), module = join(moduleDir, base + ".js"), receipt = join(moduleDir, "🧾️receipt.json");
async function digest(path: string) { const before = await stat(path); const hash = createHash("sha256"); let bytes = 0; for await (const chunk of createReadStream(path)) { hash.update(chunk); bytes += chunk.length; } const after = await stat(path); if (!before.isFile() || before.ino !== after.ino || before.size !== after.size || before.mtimeMs !== after.mtimeMs || bytes !== after.size) throw Error("checked input changed while hashing: " + path); return { sha256: hash.digest("hex"), bytes }; }
async function requireDigest(path: string, expected: { sha256: string; bytes: number }) { const actual = await digest(path); if (actual.sha256 !== expected.sha256 || actual.bytes !== expected.bytes) throw Error("checked input changed: " + path); }
await requireDigest(bridge, provenance.bridge);
await requireDigest(module, provenance.rewrittenModule);
const receiptBytes = await readFile(receipt);
if (createHash("sha256").update(receiptBytes).digest("hex") !== provenance.receiptSha256) throw Error("checked receipt changed");
const entryBytes = await readFile(join(stage, "🧾️entry.json"));
if (createHash("sha256").update(entryBytes).digest("hex") !== provenance.stageEntrySha256) throw Error("checked stage entry changed");
const entry = JSON.parse(entryBytes.toString("utf8"));
if (entry.digest !== provenance.stageKey || basename(stage) !== provenance.stageKey || entry.key?.inputs?.component !== expectedComponent || provenance.component.sha256 !== expectedComponent || JSON.parse(receiptBytes.toString("utf8")).wasmSha256 !== expectedComponent) throw Error("checked component/stage binding changed");
const cores: Map<string, { sha256: string; bytes: number }> = new Map();
for (const row of provenance.stageFiles) if (/^semio_hub_remodel_component\.core\d*\.wasm$/u.test(row.path)) cores.set(row.path, row);
if (cores.size !== 3 || cores.get(base + ".core.wasm")?.sha256 !== expectedCore) throw Error("checked core inventory differs");
for (const [name, expected] of cores) await requireDigest(join(stage, name), expected);
const inside = (root: string, file: string) => { const part = relative(root, file); return part !== "" && part.split(sep)[0] !== ".." && !isAbsolute(part); };
const probe = join(ticket, "folder-guest-web.ts"), timing = join(ticket, "restore-host-timing.ts"), loaded = new Set<string>();
const bundle = await Bun.build({ entrypoints: [probe], target: "bun", format: "esm", define: { "import.meta.vitest": "undefined" }, plugins: [{ name: "captured-source", setup(builder) {
  builder.onResolve({ filter: /🧪️tests\//u }, ({ path }) => ({ path, external: true }));
  builder.onResolve({ filter: /^@semio-tech\//u }, ({ path }) => { const found = Bun.resolveSync(path, sourceRoot); const base = inside(pinned, found) ? pinned : inside(workspace, found) ? workspace : undefined; if (base) return { path: join(sourceRoot, relative(base, found)) }; if (!inside(sourceRoot, found)) throw Error("dependency is not in the captured source: " + path); return { path: found }; });
  builder.onResolve({ filter: /^\.\./u }, ({ path, resolveDir }) => { if (resolveDir !== ticket) return; const found = resolve(resolveDir, path); if (inside(workspace, found) && !inside(ticket, found)) return { path: join(sourceRoot, relative(workspace, found)) }; });
  builder.onLoad({ filter: /.*/u }, ({ path }) => { if (path !== probe && path !== timing && !inside(sourceRoot, path)) throw Error("source outside captured diagnostic tree: " + path); loaded.add(path); });
} }] });
if (!bundle.success || bundle.outputs.length !== 1) throw Error("captured Bun probe bundle failed: " + bundle.logs.join("; "));
const output = join(generated, "bun-probe.mjs");
await writeFile(output, await bundle.outputs[0].text());
const guestProbe = await import(pathToFileURL(output).href);
const bridgeModule = await import(pathToFileURL(bridge).href);
const factory = await import(pathToFileURL(module).href);
if (typeof guestProbe.run !== "function" || typeof bridgeModule.createActorApi !== "function" || typeof factory.instantiate !== "function" || typeof WebAssembly.Suspending !== "function" || typeof WebAssembly.promising !== "function") throw Error("Bun guest setup is unavailable");
const makeFetch = (archive: string, document: string) => (async (input: string | URL | Request) => {
  const name = input instanceof Request ? input.url : String(input);
  if (name === "/frontier-archive") return new Response(Bun.file(archive), { headers: { "content-type": "application/octet-stream", "semio-folder-document": document } });
  let url: URL; try { url = new URL(name); } catch { throw Error("unexpected probe URL: " + name); }
  if (url.protocol !== "file:") throw Error("unexpected non-file probe URL");
  url.search = ""; const path = fileURLToPath(url), leaf = basename(path);
  if (path === receipt) return new Response(Bun.file(receipt), { headers: { "content-type": "application/json" } });
  if (path === join(moduleDir, leaf) && cores.has(leaf)) return new Response(Bun.file(join(stage, leaf)), { headers: { "content-type": "application/wasm" } });
  throw Error("unexpected file probe URL: " + path);
}) as typeof fetch;
if (!process.argv.includes("--run")) {
  const adapter = makeFetch(receipt, "setup-only");
  const coreName = base + ".core2.wasm", url = pathToFileURL(join(moduleDir, coreName)); url.searchParams.set("h", "verified");
  const coreResponse = await adapter(url); const coreBytes = new Uint8Array(await coreResponse.arrayBuffer());
  if (coreResponse.headers.get("content-type") !== "application/wasm" || createHash("sha256").update(coreBytes).digest("hex") !== cores.get(coreName)?.sha256) throw Error("stage fetch routing differs");
  const fixture = await adapter("/frontier-archive");
  if (fixture.headers.get("semio-folder-document") !== "setup-only" || fixture.status !== 200) throw Error("archive fetch routing differs");
  let refused = false; try { await adapter("https://example.invalid/unexpected"); } catch { refused = true; }
  if (!refused) throw Error("unexpected network route was accepted");
  console.log(JSON.stringify({ ok: true, mode: "setup", sourceRoot, stage: provenance.stageKey, inputs: loaded.size, fetchAdapterChecked: true, wasmCompiled: false, guestStarted: false })); process.exit(0);
}
const captureId = process.env.SEMIO_DIAGNOSTIC_CAPTURE_ID;
const captures: { id: string; archive: string; document: string; bytes: number; sha256: string }[] = JSON.parse(await readFile(join(ticket, "folder-captures.json"), "utf8"));
const capture = captures.find(row => row.id === captureId);
if (!capture || capture.archive.split("/").some(part => part === ".." || part === "")) throw Error("known captured fixture ID required");
const archive = join(ticket, "🗑️generated", "release-1226", capture.archive), document = capture.document;
const archiveFacts = await digest(archive); if (archiveFacts.sha256 !== capture.sha256 || archiveFacts.bytes !== capture.bytes) throw Error("captured fixture digest or extent differs");
if (process.env.SEMIO_DIAGNOSTIC_GUEST_TRACE === "1") {
  const cli = await import(pathToFileURL(join(generated, "modules", "🪞️vendor", "🤝️bytecode-alliance", "🪟️preview2-shim", "cli.js")).href);
  cli._setEnv({ SEMIO_RUNTIME_DIAGNOSTICS: "1" });
}
const originalFetch = globalThis.fetch;
globalThis.fetch = makeFetch(archive, document);
try { const result = await guestProbe.run(pathToFileURL(bridge).href, "continuous", false); console.log(JSON.stringify({ diagnostic: "bun-unoptimized-guest", stage: provenance.stageKey, fixture: archiveFacts, result })); }
finally { globalThis.fetch = originalFetch; }
