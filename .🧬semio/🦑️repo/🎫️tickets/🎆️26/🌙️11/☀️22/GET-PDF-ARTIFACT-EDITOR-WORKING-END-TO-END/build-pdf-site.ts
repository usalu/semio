import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { homedir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { gzipSync } from "node:zlib";
import { markSiteOutput, siteOutput } from "./site-output.mjs";
import { projectPdfPlayground } from "./pdf-playground-projection.mjs";

/** 🌍️ Graph-free production build of the PDF 1.7 editor for a plain static host at the domain root (pdf.semio-tech.com): activates
 * stdio + stdio-pdf from the staged browser modules, runs the Vite production build into `🗑️generated/site` and audits that tree.
 * Usage from the workspace root: `SEMIO_MACHINE_STATE_DIRECTORY=<state of the staged modules> repo tools exec --light bun -- <this file> [build|audit] [prototype|release] [--stale]`;
 * `PDF_SITE_NAME` names another folder under `🗑️generated`, so that a served build stays untouched; `--stale` builds from modules that lag behind the live sources. Publish the result with `make-site.py`.
 * @see ./STATIC-SITE-2026-12-24.md */

const root = process.cwd(), generated = join(import.meta.dir, "🗑️generated");
const domain = "pdf.semio-tech.com", variant = "stdio-pdf-1-7", pluginId = "stdio-pdf", dormant = ["stdio"];
const flags = process.argv.slice(2), command = flags.includes("audit") ? "audit" : "build", profile = flags.includes("release") ? "release" : "prototype";
const site = siteOutput(generated, process.env.PDF_SITE_NAME ?? "site", command === "build");
const files = (directory: string): string[] => readdirSync(directory, { withFileTypes: true }).flatMap(entry => entry.isDirectory() ? files(join(directory, entry.name)) : [join(directory, entry.name)]);
const megabytes = (bytes: number) => Math.round(bytes / 2 ** 20 * 100) / 100;

async function activate(): Promise<void> {
  const os = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules"), registry = join(os, "🔌️plugin/📇️registry");
  const { closeProjectedPluginV1, readGeneratedCatalogProjection, registryModuleDirectories } = await import(join(registry, "📖️catalog-view/🟦️.ts"));
  const { renderPlaygroundSessionTypeScript } = await import(join(registry, "🎮️playground/🧭️session/🟦️.ts"));
  const { moduleDirectoryName, MODULE_BRIDGE_FILE } = await import(join(registry, "📦️deployment/🟦️.ts"));
  const { builtPluginModulesRootIn, playgroundSessionsRootV1, preparedComponentVerdict } = await import(join(os, "🧑‍💻dev/♻️activation/🟦️.ts"));
  const { stagedComponentFacts } = await import(join(os, "🧑‍💻dev/♻️activation/🔍️freshness/🟦️.ts"));
  const catalog = readGeneratedCatalogProjection(join(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"));
  const closure: string[] = closeProjectedPluginV1(pluginId, catalog.entries, undefined);
  const entries = catalog.entries.filter((row: { pluginId: string }) => closure.includes(row.pluginId));
  const modules = builtPluginModulesRootIn(root, profile), directories = registryModuleDirectories(catalog.entries);
  for (const id of closure) {
    const directory = join(modules, moduleDirectoryName(id, directories));
    if (!existsSync(join(directory, MODULE_BRIDGE_FILE))) throw new Error(`no staged ${profile} module at ${directory}`);
    const verdict = preparedComponentVerdict(stagedComponentFacts(modules, id, root), {});
    console.log(`module ${id}: ${verdict.kind} (${directory}, built ${statSync(join(directory, MODULE_BRIDGE_FILE)).mtime.toISOString()})`);
    if (verdict.kind !== "prepared" && !dormant.includes(id) && !flags.includes("--stale")) throw new Error(`staged module ${id} is ${verdict.kind}; describe it again or pass --stale: ${JSON.stringify(verdict).slice(0, 600)}`);
  }
  const { prototypeComponent } = JSON.parse(readFileSync(join(root, "✏️s/🧑‍💻dev/🎭️variants/📘️stdio-pdf/🧬️schema/🔣️.json"), "utf8"));
  const descriptor = JSON.parse(readFileSync(join(modules, moduleDirectoryName(pluginId, directories), "🔣️.json"), "utf8"));
  const staged = descriptor.manifest?.apps?.map((app: { id: string }) => app.id);
  const projected = projectPdfPlayground({ ...catalog, entries }, descriptor, prototypeComponent, variant);
  if (profile === "prototype" && JSON.stringify(staged) !== JSON.stringify(prototypeComponent.apps)) throw new Error(`the staged ${pluginId} module serves ${staged.join(", ")}; stage ${prototypeComponent.alternatePackage} first`);
  const session = join(playgroundSessionsRootV1(root, profile), variant);
  const contents: Record<string, string> = { "🔌️plugins.json": `${JSON.stringify(entries, null, 2)}\n`, "🎠️playgrounds.json": `${JSON.stringify(projected.playgrounds.filter((row: { variant: string }) => row.variant === variant), null, 2)}\n`, "🎮️playground-session/🟦️.ts": renderPlaygroundSessionTypeScript(variant, projected) };
  for (const [name, text] of Object.entries(contents)) {
    mkdirSync(dirname(join(session, name)), { recursive: true });
    writeFileSync(join(session, name), text);
  }
  writeFileSync(join(session, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: `playground-session:${variant}`, files: Object.keys(contents).sort() }));
}

async function stageRuntimeAssets(products: string): Promise<void> {
  const { runtimeAssetStageTrees } = await import(join(root, "🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🟦️.ts"));
  for (const tree of runtimeAssetStageTrees(products, profile)) {
    mkdirSync(tree.root, { recursive: true });
    for (const file of tree.files) copyFileSync(join(root, file.source), join(tree.root, file.name));
    writeFileSync(join(tree.root, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: tree.owner, files: tree.files.map((file: { name: string }) => file.name) }));
  }
}

const memoryPlugin = () => Object.fromEntries([["name", "pdf-site-memory"], ...["buildEnd", "renderStart", "generateBundle", "writeBundle", "closeBundle"].map(hook => [hook, () => console.log(`memory ${hook}: ${megabytes(process.memoryUsage().rss)} MB resident`)])]) as { name: string };

/** ⚖️ Reports what the largest chunk is made of, grouped by owner, so growth is seen at build time. */
const weightPlugin = () => ({ name: "pdf-site-weight", generateBundle(_options: unknown, bundle: Record<string, { type: string; fileName: string; code?: string; modules?: Record<string, { renderedLength: number }> }>) {
  const largest = Object.values(bundle).filter(file => file.type === "chunk").sort((left, right) => right.code!.length - left.code!.length)[0]!;
  const owners = new Map<string, number>();
  for (const [id, module] of Object.entries(largest.modules!)) {
    const path = id.split("?")[0]!.replace(/^\0/u, ""), dependency = path.match(/node_modules\/((?:@[^/]+\/)?[^/]+)/u);
    const owner = dependency ? dependency[1]! : path.replace(root, "").split("/").slice(0, 11).join("/");
    owners.set(owner, (owners.get(owner) ?? 0) + module.renderedLength);
  }
  console.log(`largest chunk ${largest.fileName}: ${largest.code!.length} characters`);
  const parents = new Map<string, string | null>(), queue = [...(this as any).getModuleIds()].filter(id => (this as any).getModuleInfo(id).isEntry);
  for (const id of queue) parents.set(id, null);
  for (let at = 0; at < queue.length; at++) for (const next of (this as any).getModuleInfo(queue[at]!).importedIds) if (!parents.has(next)) { parents.set(next, queue[at]!); queue.push(next); }
  for (const dynamic of (this as any).getModuleIds()) if (!parents.has(dynamic) && (this as any).getModuleInfo(dynamic).dynamicImporters.length) { parents.set(dynamic, null); const more = [dynamic]; for (let at = 0; at < more.length; at++) for (const next of (this as any).getModuleInfo(more[at]!).importedIds) if (!parents.has(next)) { parents.set(next, more[at]!); more.push(next); } }
  for (const wanted of ["node_modules/three-stdlib/", "node_modules/three/build/", "node_modules/@react-three/fiber/", "node_modules/@react-three/drei/", "node_modules/@xyflow/react/"]) {
    const found = Object.keys(largest.modules!).find(id => id.includes(wanted)), chain: string[] = [];
    for (let id = found ?? null; id; id = parents.get(id) ?? null) chain.push(id.replace(root, ""));
    console.log(`import chain ${wanted}\n    ${chain.reverse().join("\n    ")}`);
  }
  for (const [owner, length] of [...owners].sort((left, right) => right[1] - left[1]).slice(0, 40)) console.log(`weight ${length} ${owner}`);
} });

async function produce(): Promise<void> {
  delete process.env.S_DATA_DIR;
  Object.assign(process.env, { SEMIO_PLUGIN: variant, SEMIO_RENDERER: "react", SEMIO_BUILD_MODE: profile, NODE_ENV: "production", VITE_SEMIO_PLUGIN: variant, VITE_SEMIO_RENDERER: "react", VITE_SEMIO_APP_ID: "s.stdio.pdf@1.7/*#editor", S_LOCAL_ONLY: "1", S_HUB_URL: "", SEMIO_PLUGIN_CATALOG: join(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated") });
  await activate();
  const { repositoryCachePartitionRootDataV1 } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts"));
  const products = repositoryCachePartitionRootDataV1(root, "products");
  await stageRuntimeAssets(products);
  process.env.SEMIO_VITE_CACHE_DIRECTORY = join(products, "vite", "pdf-site");
  const { build } = createRequire(join(root, "package.json"))("vite") as typeof import("vite");
  await build({ mode: profile, configFile: join(root, "✏️s/🧑‍💻dev/🎭️variants/📘️stdio-pdf/🏗️builder/🌐️vite/🟦️.ts"), configLoader: "native", base: "/", build: { outDir: site, emptyOutDir: true, sourcemap: false, minify: "esbuild", reportCompressedSize: false, rollupOptions: { maxParallelFileOps: 4 } }, esbuild: { keepNames: true, legalComments: "none" }, plugins: [memoryPlugin(), weightPlugin()] });
  dropDormantCode(join(site, "🔌️plugin-modules"));
  await refreshSharedRuntime(join(site, "🔌️plugin-modules"));
  writeFileSync(join(site, "CNAME"), `${domain}\n`);
  writeFileSync(join(site, ".nojekyll"), "");
  markSiteOutput(site);
}

/** 🧵️ Writes the shard worker and the WASI browser shim from their live sources, since the shared staged copy is only as new as the last component staging. */
async function refreshSharedRuntime(modules: string): Promise<void> {
  const { shardWorkerSource } = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts"));
  const { ensurePreview2ShimVendorAt } = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🩹️preview2-shim-patches/🟦️.ts"));
  const worker = files(modules).find(path => path.endsWith("shard-worker.js")), clocks = files(modules).filter(path => path.endsWith("preview2-shim/clocks.js"));
  if (!worker || clocks.length !== 1) throw new Error(`expected one shard worker and one shim, found ${worker ? 1 : 0} and ${clocks.length}`);
  const before = readFileSync(clocks[0]!, "utf8");
  ensurePreview2ShimVendorAt(dirname(clocks[0]!), root);
  console.log(`shim clocks: ${before === readFileSync(clocks[0]!, "utf8") ? "already current" : "replaced the staged copy"}`);
  const source = shardWorkerSource(), stale = readFileSync(worker, "utf8") !== source;
  writeFileSync(worker, source);
  console.log(`shard worker: ${stale ? "replaced the staged copy" : "already current"} (${source.length} characters)`);
}

/** 🧊️ Removes the bridge and component code of dependencies the pinned app never activates: it opens PDF files only, so the host reads their descriptor and nothing else. */
function dropDormantCode(modules: string): void {
  for (const id of dormant) {
    const directory = readdirSync(modules).find(name => name.replace(/^[^a-z0-9]+/u, "") === id);
    if (!directory) throw new Error(`no published module directory for ${id}`);
    for (const path of files(join(modules, directory))) if (/(?:_component(?:\.core\d*\.wasm(?:\.gz\.bin)?|\.js|\.d\.ts)|🌉️bridge\.js)$/u.test(path)) rmSync(path);
  }
}

function audit(): string[] {
  const problems: string[] = [], notes: Record<string, Set<string>> = {};
  const note = (kind: string, value: string) => (notes[kind] ??= new Set()).add(value);
  for (const name of ["index.html", "404.html", "favicon.ico", "CNAME", ".nojekyll"]) if (!existsSync(join(site, name))) problems.push(`missing ${name}`);
  const secrets = /-----BEGIN [A-Z ]*PRIVATE KEY-----\s*[A-Za-z0-9+/=]{40}|sk-ant-[A-Za-z0-9_-]{20,}|ghp_[A-Za-z0-9]{30,}|AKIA[0-9A-Z]{16}/u;
  const machine = [homedir(), root].map(path => Buffer.from(path).toString("latin1"));
  const rows = files(site).map(path => {
    const name = relative(site, path), bytes = readFileSync(path), size = bytes.byteLength;
    const packed = /\.(?:gz\.bin|woff2|png|jpg|webp)$/u.test(name) ? size : gzipSync(bytes, { level: 6 }).byteLength;
    const text = bytes.toString("latin1");
    if (size > 100 * 2 ** 20) problems.push(`over 100 MB: ${name}`);
    if (path.length > 256) problems.push(`path exceeds 256 characters: ${name}`);
    if (name.endsWith(".map")) problems.push(`source map: ${name}`);
    if (/\.(?:js|mjs|css)$/u.test(name) && /[#@] sourceMappingURL=(?!data:)[\w./-]+\.map/u.test(text)) note("sourceMappingURL comment", name);
    if (machine.some(path => text.includes(path))) problems.push(`machine path in ${name}`);
    for (const match of text.matchAll(/\/Users\/[A-Za-z0-9._-]+\/[A-Za-z0-9._/-]{0,60}/gu)) note("/Users/ text", `${name}: ${match[0]}`);
    if (secrets.test(text)) problems.push(`secret-like text in ${name}`);
    for (const match of text.matchAll(/(?:https?|wss?):\/\/(?:127\.0\.0\.1|localhost|\[::1\])(?::\d+)?/gu)) note("loopback address", `${name}: ${match[0]}`);
    if (/\.(?:js|mjs|html|css)$/u.test(name)) {
      for (const match of bytes.toString("utf8").matchAll(/(?:\bimport\(\s*|\bimport\s*|\bfrom\s*|new URL\(\s*|\b(?:src|href)=|url\()(["'`])((?:\.{1,2}\/|\/(?!\/))[^"'`$?#\s)]*\.(?:js|mjs|css|wasm|gz\.bin|json|svg|png|ico|woff2?|ttf|otf))(?:[?#][^"'`]*)?\1/gu)) {
        const link = decodeURIComponent(match[2]!), target = link.startsWith("/") ? join(site, link) : resolve(dirname(path), link);
        if (!existsSync(target)) note("unresolved reference", `${name} -> ${link}`);
      }
      for (const match of text.matchAll(/getCoreModule\((["'])([^"']+)\1\)/gu)) if (!existsSync(join(dirname(path), match[2]!))) problems.push(`missing component core: ${name} -> ${match[2]}`);
    }
    return { name, size, packed };
  });
  const sum = (key: "size" | "packed") => rows.reduce((total, row) => total + row[key], 0);
  if (sum("size") > 2 ** 30) problems.push("site over 1 GB");
  const kinds = [...new Set(rows.map(row => row.name.endsWith(".wasm.gz.bin") ? ".wasm.gz.bin" : row.name.slice(row.name.lastIndexOf("."))))];
  const byKind = Object.fromEntries(kinds.map(kind => { const own = rows.filter(row => row.name.endsWith(kind)); return [kind, { files: own.length, megabytes: megabytes(own.reduce((total, row) => total + row.size, 0)), gzipped: megabytes(own.reduce((total, row) => total + row.packed, 0)) }]; }));
  console.log(JSON.stringify({ files: rows.length, megabytes: megabytes(sum("size")), gzippedMegabytes: megabytes(sum("packed")), largest: [...rows].sort((left, right) => right.size - left.size).slice(0, 8).map(row => [row.name, megabytes(row.size), megabytes(row.packed)]), byKind, notes: Object.fromEntries(Object.entries(notes).map(([kind, values]) => [kind, { count: values.size, first: [...values].slice(0, 25) }])), problems }, null, 1));
  return problems;
}

if (command === "build") await produce();
if (audit().length) throw new Error("site audit failed");
console.log(`${command === "build" ? "built and audited" : "audited"} ${profile} site at ${site}`);
