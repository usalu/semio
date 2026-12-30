/** 🧪 Checked, ticket-only raw guest reproduction; it creates no release receipt. */
import { createHash } from "node:crypto";
import { createReadStream, realpathSync } from "node:fs";
import { mkdir, readFile, stat, writeFile } from "node:fs/promises";
import { basename, isAbsolute, join, relative, resolve, sep } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const ticket = import.meta.dir, workspace = resolve(ticket, "../../../../../../.."), pinned = join(process.env.HOME ?? "", ".rb", "rc-bdc1");
const sourceRoot = resolve(process.env.SEMIO_PHOTO_SOURCE_ROOT ?? "");
const expectedRoot = join(process.env.HOME ?? "", ".rb", "o", "9832", "c", "8fee71f62341");
if (sourceRoot !== expectedRoot) throw Error("the sealed 8fee source root is required");
const outputDir = join(ticket, "🗑️generated", "three-photo-guest");
await mkdir(outputDir, { recursive: true });
const fixtures = [
  { name: "shell-photo-0.jpg", bytes: 23440, sha256: "361b0ed4d69eeeb40be9979a65d2eb60acccc6959d78349d04fafae483dd59d4" },
  { name: "shell-photo-1.jpg", bytes: 24609, sha256: "aeb1195031ac60b4468990a5b8cb2c629294601fda03562626408aaff92188df" },
  { name: "shell-photo-2.jpg", bytes: 25108, sha256: "d933d95f18dd71ac966ea565dbe0e8f4771336ce2dbb1d5624a4a17324a9bb58" },
];
async function digest(path: string) {
  const before = await stat(path), hash = createHash("sha256"); let bytes = 0;
  for await (const chunk of createReadStream(path)) { hash.update(chunk); bytes += chunk.length; }
  const after = await stat(path);
  if (!before.isFile() || before.ino !== after.ino || before.size !== after.size || before.mtimeMs !== after.mtimeMs || bytes !== after.size) throw Error("input changed while hashing: " + path);
  return { sha256: hash.digest("hex"), bytes };
}
async function requireDigest(path: string, expected: { sha256: string; bytes: number }) {
  const actual = await digest(path);
  if (actual.sha256 !== expected.sha256 || actual.bytes !== expected.bytes) throw Error("checked input changed: " + path);
}
const fixtureDir = join(ticket, "🗑️generated", "release-1226", "empty-window-import-0941");
for (const fixture of fixtures) await requireDigest(join(fixtureDir, fixture.name), fixture);
const inside = (root: string, file: string) => { const part = relative(root, file); return part !== "" && part.split(sep)[0] !== ".." && !isAbsolute(part); };
const entrypoint = join(ticket, "🧪️browser-remodel-guest-web.ts"), loaded = new Set<string>();
const dependencyRoot = realpathSync(join(sourceRoot, "node_modules"));
const build = await Bun.build({ entrypoints: [entrypoint], target: "bun", format: "esm", define: { "import.meta.vitest": "undefined" }, plugins: [{ name: "exact-8fee-source", setup(builder) {
  builder.onResolve({ filter: /🧪️tests\//u }, ({ path }) => ({ path, external: true }));
  builder.onResolve({ filter: /^@semio-tech\//u }, ({ path }) => { const found = Bun.resolveSync(path, sourceRoot); const base = inside(pinned, found) ? pinned : inside(workspace, found) ? workspace : undefined; if (base) return { path: join(sourceRoot, relative(base, found)) }; if (!inside(sourceRoot, found)) throw Error("dependency outside sealed source: " + path); return { path: found }; });
  builder.onResolve({ filter: /^\.\./u }, ({ path, resolveDir }) => { if (resolveDir !== ticket) return; const found = resolve(resolveDir, path); if (inside(workspace, found) && !inside(ticket, found)) return { path: join(sourceRoot, relative(workspace, found)) }; });
  builder.onLoad({ filter: /.*/u }, ({ path }) => { if (path !== entrypoint && path !== join(ticket, "photo-terminal-matcher.ts") && path !== join(ticket, "photo-history-witness.ts") && !inside(sourceRoot, path) && !inside(dependencyRoot, path)) throw Error("unexpected probe input: " + path); loaded.add(path); });
} }] });
if (!build.success || build.outputs.length !== 1) throw Error("photo probe bundle failed: " + build.logs.join("; "));
const output = join(outputDir, "photo-probe.mjs"), bundleBytes = await build.outputs[0].arrayBuffer();
await writeFile(output, new Uint8Array(bundleBytes));
const bundleSha256 = createHash("sha256").update(new Uint8Array(bundleBytes)).digest("hex");
const externalInputs = await Promise.all([...loaded].filter(path => inside(dependencyRoot, path)).sort().map(async path => ({ path: relative(dependencyRoot, path), ...await digest(path) })));
if (!process.argv.includes("--run")) { console.log(JSON.stringify({ ok: true, mode: "bundle-only", sourceRoot, bundleSha256, inputs: loaded.size, externalInputs, fixtures, guestStarted: false, wasmCompiled: false })); process.exit(0); }
const run = process.env.SEMIO_DIAGNOSTIC_PREPARED_RUN, component = process.env.SEMIO_DIAGNOSTIC_EXPECT_COMPONENT_SHA256, core = process.env.SEMIO_DIAGNOSTIC_EXPECT_CORE_SHA256;
if (!run || !/^[a-z0-9][a-z0-9-]{0,40}$/u.test(run) || !component || !/^[a-f0-9]{64}$/u.test(component) || !core || !/^[a-f0-9]{64}$/u.test(core)) throw Error("exact checked run, component SHA and core SHA are required");
const prepared = join(ticket, "🗑️generated", "unoptimized-folder-diagnostic", run);
const provenance = JSON.parse(await readFile(join(prepared, "unoptimized-provenance.json"), "utf8"));
if (provenance.diagnostic !== "unoptimized-transpile-stage" || provenance.optimized !== false || provenance.sourceVerdict?.kind !== "current" || provenance.sourceRoot !== sourceRoot || !isAbsolute(provenance.stage)) throw Error("exact sealed source diagnostic provenance required");
const stage: string = provenance.stage, base = "semio_hub_remodel_component", moduleDir = join(prepared, "modules", "📸️remodel");
const bridge = join(moduleDir, "🌉️bridge.js"), module = join(moduleDir, base + ".js"), receipt = join(moduleDir, "🧾️receipt.json");
await requireDigest(bridge, provenance.bridge); await requireDigest(module, provenance.rewrittenModule);
const receiptBytes = await readFile(receipt), entryBytes = await readFile(join(stage, "🧾️entry.json"));
if (createHash("sha256").update(receiptBytes).digest("hex") !== provenance.receiptSha256 || createHash("sha256").update(entryBytes).digest("hex") !== provenance.stageEntrySha256) throw Error("checked stage or module receipt changed");
const entry = JSON.parse(entryBytes.toString("utf8")), receiptValue = JSON.parse(receiptBytes.toString("utf8"));
if (entry.digest !== provenance.stageKey || basename(stage) !== provenance.stageKey || entry.key?.inputs?.component !== component || provenance.component.sha256 !== component || receiptValue.wasmSha256 !== component || JSON.stringify(entry.files) !== JSON.stringify(provenance.stageFiles)) throw Error("component and stage identity mismatch");
const cores: Map<string, { sha256: string; bytes: number }> = new Map();
for (const item of provenance.stageFiles) if (/^semio_hub_remodel_component\.core\d*\.wasm$/u.test(item.path)) cores.set(item.path, item);
if (cores.size !== 3 || cores.get(base + ".core.wasm")?.sha256 !== core) throw Error("core inventory or primary SHA mismatch");
for (const [name, expected] of cores) await requireDigest(join(stage, name), expected);
const originalFetch = globalThis.fetch;
globalThis.fetch = (async (input: string | URL | Request) => {
  const name = input instanceof Request ? input.url : String(input), url = new URL(name);
  if (url.protocol !== "file:") throw Error("unexpected network access in raw guest probe");
  url.search = ""; const path = fileURLToPath(url), leaf = basename(path);
  if (path === receipt) return new Response(Bun.file(receipt), { headers: { "content-type": "application/json" } });
  if (path === join(moduleDir, leaf) && cores.has(leaf)) return new Response(Bun.file(join(stage, leaf)), { headers: { "content-type": "application/wasm" } });
  throw Error("unexpected raw guest file request: " + path);
}) as typeof fetch;
try {
  const guest = await import(pathToFileURL(output).href);
  if (typeof guest.run !== "function" || typeof WebAssembly.Suspending !== "function" || typeof WebAssembly.promising !== "function") throw Error("Bun guest runtime is unavailable");
  const inputs = await Promise.all(fixtures.map(async row => ({ name: row.name, dataUrl: "data:image/jpeg;base64," + Buffer.from(await readFile(join(fixtureDir, row.name))).toString("base64") })));
  const barrier = process.argv.includes("--terminal-barrier");
  const result = await guest.run(undefined, "three-photos", undefined, false, pathToFileURL(bridge).href, undefined, undefined, false, undefined, false, inputs, barrier);
  console.log(JSON.stringify({ diagnostic: "raw-unoptimized-guest", optimized: false, sourceRoot, stage: provenance.stageKey, component, core, bundleSha256, externalInputs, fixtures, result }));
  if (!result.ok) process.exitCode = 1;
} finally { globalThis.fetch = originalFetch; }
