/** 🥾️ Makes the browser products of the CAD playground outside the managed driver, from the repository's own producer functions. Called by boot-live.sh. */
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { dirname, join, relative, resolve } from "node:path";
import { spawnSync } from "node:child_process";

const LIVE = process.env.BOOT_LIVE_ROOT!;
const SOURCE = process.env.BOOT_SOURCE_ROOT ?? LIVE;
const OS = join(LIVE, "🧰️framework/🛍️products/💻️os/🔨️modules");
const PLUGIN = join(OS, "🔌️plugin");
const WEB = join(PLUGIN, "🌐️browser-bundle");
const LIB = join(LIVE, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const load = (path: string) => import(path);
const products = join(LIVE, ".cache/b/p/m");
const INSTANCE = process.env.BOOT_INSTANCE ?? join(process.env.HOME!, ".sbc/i/cad");
const MODULES = join(INSTANCE, "modules"), EXTENSIONS = join(INSTANCE, "extensions"), ACTIVATION = join(INSTANCE, "activation"), CATALOG = join(LIVE, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated");

const COMPONENTS: Record<string, { package: string; owner: string; directory: string; extends?: string }> = {
  cad: { package: "semio-hub-cad-component", owner: "🌎️hub/🧩️compositions/📐️cad/🧩️component", directory: "📐️cad" },
  "cad-extension-aec-building": { package: "semio-s-plugin-cad-aec-building-component", owner: "✏️s/🔌️plugins/📐️cad/🧩️extensions/🏢️aec-building/🧩️component", directory: "🏢️cad-extension-aec-building", extends: "cad" },
  "cad-extension-aec-building-energy": { package: "semio-s-plugin-cad-aec-energy-component", owner: "✏️s/🔌️plugins/📐️cad/🧩️extensions/🔥️aec-building-energy/🧩️component", directory: "🔥️cad-extension-aec-building-energy", extends: "cad" },
  "cad-extension-aec-building-structure": { package: "semio-s-plugin-cad-aec-structure-component", owner: "✏️s/🔌️plugins/📐️cad/🧩️extensions/🏛️aec-building-structure/🧩️component", directory: "🏟️cad-extension-aec-building-structure", extends: "cad" },
  "cad-extension-spatial-shape": { package: "semio-s-plugin-cad-spatial-shape-component", owner: "✏️s/🔌️plugins/📐️cad/🧩️extensions/📐️spatial-shape/🧩️component", directory: "🔷️cad-extension-spatial-shape", extends: "cad" },
};
const component = (id: string) => COMPONENTS[id] ?? (() => { throw Error("Unknown component " + id); })();

/** 🎚️ Prints the NUL-separated Cargo arguments of one component: the profile selectors the driver would issue. */
async function cargoArguments(id: string): Promise<void> {
  const { renderCargoProfileConfigurationV1, cargoProfileInvocationArgumentsV1 } = await load(join(LIB, "🏗️build/🎚️mode/🦀️profile/🟦️.ts"));
  const row = component(id);
  const manifest = join(SOURCE, row.owner, "📦️packages/🦀️rust/Cargo.toml");
  const { package: { workspace } } = Bun.TOML.parse(readFileSync(manifest, "utf8")) as { package: { workspace: string } };
  const workspaceManifest = relative(SOURCE, resolve(dirname(manifest), workspace, "Cargo.toml")).replaceAll("\\", "/");
  const rendered = renderCargoProfileConfigurationV1({ version: 1, mode: (process.env.GUEST_MODE ?? "prototype") as "prototype", target: "wasm32-wasip2", producer: "artifact", operation: "build", compositions: [row.package] }, workspaceManifest, "repository");
  process.stdout.write(cargoProfileInvocationArgumentsV1(["build", "--locked", "--manifest-path", manifest, "--target", "wasm32-wasip2", "-p", row.package], rendered).map((one: string) => process.env.GUEST_NAMES === "1" ? one.replace('strip="symbols"', 'strip="none"') : one).join("\0") + "\0");
}

/** 🧺️ Publishes the preview2 vendor shims and the shard worker into the private module root. */
async function support(): Promise<void> {
  const { ensurePreview2ShimVendorAt } = await load(join(WEB, "🏗️materialization/🩹️preview2-shim-patches/🟦️.ts"));
  const { shardWorkerSource } = await load(join(WEB, "🏗️materialization/🧵️shard-worker-source/🟦️.ts"));
  const { SHARD_WORKER_FILE } = await load(join(WEB, "🏗️materialization/🧾️contract/🟦️.ts"));
  const { PREVIEW2_VENDOR_RELATIVE } = await load(join(WEB, "🕸️imports/🟦️.ts"));
  const { MODULE_SHARD_DIRECTORY } = await load(join(PLUGIN, "📇️registry/📦️deployment/🟦️.ts"));
  ensurePreview2ShimVendorAt(join(MODULES, PREVIEW2_VENDOR_RELATIVE), LIVE);
  mkdirSync(join(MODULES, MODULE_SHARD_DIRECTORY), { recursive: true });
  writeFileSync(join(MODULES, MODULE_SHARD_DIRECTORY, SHARD_WORKER_FILE), shardWorkerSource());
  console.log("support ok " + MODULES);
}

/** 🧩️ Transpiles one built component, assembles its browser module and describes it from its own bytes. */
async function materialize(id: string, wasm: string, commit: boolean): Promise<void> {
  const row = component(id), base = row.package.replaceAll("-", "_");
  const { transpilePluginComponentModulesAsync, rewritePreview2ShimImports } = await load(join(WEB, "🏗️materialization/🟦️.ts"));
  const { hostShimSource } = await load(join(WEB, "🏗️materialization/🪢️host-shim-source/🟦️.ts"));
  const { monolithicComponentTable, pluginComponentBridgeSource } = await load(join(WEB, "🏗️materialization/🌉️component-bridge-source/🟦️.ts"));
  const { PLUGIN_HOST_SHIM_FILE } = await load(join(WEB, "🏗️materialization/🧾️contract/🟦️.ts"));
  const { PLUGIN_DESCRIPTOR_PROBE_SOURCE, finalizePluginDescriptor } = await load(join(WEB, "🛂️descriptor/🟦️.ts"));
  const { PREVIEW2_VENDOR_RELATIVE } = await load(join(WEB, "🕸️imports/🟦️.ts"));
  const { MODULE_BRIDGE_FILE } = await load(join(PLUGIN, "📇️registry/📦️deployment/🟦️.ts"));
  const work = join(INSTANCE, "work", id), transpiled = join(work, "transpiled"), module = join(MODULES, row.directory);
  rmSync(work, { recursive: true, force: true });
  mkdirSync(transpiled, { recursive: true });
  console.log(`transpile ${wasm} (${statSync(wasm).size} bytes)`);
  await transpilePluginComponentModulesAsync(wasm, transpiled, base, { repoRoot: LIVE, mode: "prototype", environment: process.env, preview2VendorDir: join(MODULES, PREVIEW2_VENDOR_RELATIVE) });
  rmSync(module, { recursive: true, force: true });
  cpSync(transpiled, module, { recursive: true });
  writeFileSync(join(module, PLUGIN_HOST_SHIM_FILE), hostShimSource());
  rewritePreview2ShimImports(join(module, base + ".js"), join(MODULES, PREVIEW2_VENDOR_RELATIVE));
  console.log("describe " + id);
  const probe = spawnSync("node", ["--experimental-wasm-jspi", "--input-type=module", "--eval", PLUGIN_DESCRIPTOR_PROBE_SOURCE, join(module, base + ".js")], { cwd: LIVE, maxBuffer: 64 * 1048576, timeout: 600_000 });
  if (probe.status !== 0) throw Error("describe() probe failed: " + String(probe.stderr).slice(-4000));
  const descriptor = finalizePluginDescriptor(Buffer.from(String(probe.stdout).trim(), "base64"), id);
  writeFileSync(join(module, "🔣️.json"), descriptor.json);
  writeFileSync(join(module, "🛂️.descriptor.semio"), descriptor.pack);
  writeFileSync(join(module, MODULE_BRIDGE_FILE), pluginComponentBridgeSource(base, monolithicComponentTable(JSON.parse(descriptor.json), base)));
  writeFileSync(join(module, ".semio-artifact.json"), JSON.stringify({ owner: "boot-live:" + id }) + "\n");
  if (commit) for (const [name, bytes] of [["🔣️.json", descriptor.json], ["🛂️.descriptor.semio", descriptor.pack]] as const) {
    const path = join(LIVE, row.owner, name);
    if (Buffer.from(bytes).equals(readFileSync(path))) continue;
    writeFileSync(path, bytes);
    console.log("descriptor updated in the live tree: " + path);
  }
  console.log("module ok " + module);
}

/** 📇️ Regenerates the live generated catalog from the committed descriptors, as the dev build does before it selects targets; the browser entry imports these files. */
async function catalog(): Promise<void> {
  const { renderCatalogFiles, publishCatalogFilesV1 } = await load(join(PLUGIN, "📇️registry/📽️projection/🟦️.ts"));
  const { parseCatalogPublicationV1 } = await load(join(PLUGIN, "📇️registry/📣️publication/🟦️.ts"));
  const publication = parseCatalogPublicationV1(JSON.parse(readFileSync(join(CATALOG, "📣️publication.json"), "utf8")));
  const { files, entries, diagnostics } = renderCatalogFiles(LIVE, undefined, "exclude", publication);
  if (!entries.some((row: { pluginId: string }) => row.pluginId === "cad")) throw Error("cad stays withheld: " + JSON.stringify(diagnostics.filter((row: { pluginId: string }) => row.pluginId.startsWith("cad"))));
  publishCatalogFilesV1(CATALOG, files);
  console.log(`catalog ok: ${entries.map((row: { pluginId: string }) => row.pluginId).join(", ")} admitted, ${diagnostics.length} withheld`);
}

/** 📼️ Captures the browser catalogue from the precise deployed component descriptors. */
async function privateCatalog(captureRoot: string, rendererDiagnostic: boolean): Promise<void> {
  const relativeCatalog = relative(LIVE, CATALOG);
  const target = join(captureRoot, relativeCatalog);
  if (target === CATALOG) throw Error("The catalogue capture must have a private output root");
  const { renderCatalogFiles, publishCatalogFilesV1 } = await load(join(PLUGIN, "📇️registry/📽️projection/🟦️.ts"));
  const { TAXONOMY, DESCRIPTOR_JSON_REL_PATH } = await load(join(PLUGIN, "📇️registry/🔎️discovery/🟦️.ts"));
  const { registryCatalogInputView } = await load(join(LIB, "📦️packages/🟦️typescript/📇️inventory/🟦️.ts"));
  const { parseCatalogPublicationV1 } = await load(join(PLUGIN, "📇️registry/📣️publication/🟦️.ts"));
  const { MODULE_BRIDGE_FILE } = await load(join(PLUGIN, "📇️registry/📦️deployment/🟦️.ts"));
  const publication = parseCatalogPublicationV1(JSON.parse(readFileSync(join(CATALOG, "📣️publication.json"), "utf8")));
  const native = registryCatalogInputView(LIVE, TAXONOMY), descriptors = new Map<string, Buffer>();
  const required = Object.entries(COMPONENTS).filter(([, row]) => !rendererDiagnostic || !row.extends);
  for (const [id, row] of required) {
    const installed = join(row.extends ? EXTENSIONS : MODULES, row.directory);
    if (!existsSync(join(installed, MODULE_BRIDGE_FILE))) throw Error("Required executable component is absent: " + id);
    const sourcePath = resolve(LIVE, row.owner, "📦️packages/🦀️rust", ...DESCRIPTOR_JSON_REL_PATH);
    descriptors.set(relative(LIVE, sourcePath).replaceAll("\\", "/"), readFileSync(join(installed, "🔣️.json")));
  }
  const view = {
    ...native,
    kind(path: string) { return descriptors.has(path) ? "file" : native.kind(path); },
    readBytes(path: string) { return descriptors.get(path) ?? native.readBytes(path); },
    readText(path: string) { return descriptors.get(path)?.toString("utf8") ?? native.readText(path); },
  };
  const { files, entries, playgrounds, diagnostics } = renderCatalogFiles(LIVE, view, "exclude", publication);
  const admitted = new Set(entries.map((row: { pluginId: string }) => row.pluginId));
  if (!required.every(([id]) => admitted.has(id)) || !playgrounds.some((row: { variant: string }) => row.variant === "cad")) {
    throw Error("The built CAD descriptors were not admitted: " + JSON.stringify(diagnostics.filter((row: { pluginId: string }) => row.pluginId.startsWith("cad"))));
  }
  publishCatalogFilesV1(target, files);
  console.log("Captured catalogue at " + target);
}

/** 📬️ Writes the activation receipt from the modules that exist and installs the built extensions. */
async function activate(): Promise<void> {
  const { publishActivationReceipt } = await load(join(OS, "🧑‍💻dev/♻️activation/🟦️.ts"));
  const { MODULE_BRIDGE_FILE, MODULE_EXTENSION_ROUTE, MODULE_PLUGIN_ROUTE } = await load(join(PLUGIN, "📇️registry/📦️deployment/🟦️.ts"));
  const { EXTENSION_INSTALL_META } = await load(join(PLUGIN, "🏪️store/📥️installation/🟦️.ts"));
  const { rewritePreview2ShimImportSource, PREVIEW2_VENDOR_RELATIVE } = await load(join(WEB, "🕸️imports/🟦️.ts"));
  const rebuiltAt = Date.now(), plugins: { pluginId: string; artifactSha256: string; rebuiltAt: number }[] = [];
  mkdirSync(EXTENSIONS, { recursive: true });
  for (const [pluginId, row] of Object.entries(COMPONENTS)) {
    const module = join(MODULES, row.directory);
    if (!existsSync(join(module, MODULE_BRIDGE_FILE))) { console.log("not built, left out: " + pluginId); continue; }
    const hash = createHash("sha256");
    for (const name of (readdirSync(module, { recursive: true }) as string[]).sort()) { const path = join(module, name); if (statSync(path).isFile()) hash.update(name).update(readFileSync(path)); }
    const artifactSha256 = hash.digest("hex");
    plugins.push({ pluginId, artifactSha256, rebuiltAt });
    if (!row.extends) continue;
    const installed = join(EXTENSIONS, row.directory);
    rmSync(installed, { recursive: true, force: true });
    cpSync(module, installed, { recursive: true });
    for (const name of readdirSync(installed, { recursive: true }) as string[]) if (name.endsWith(".js")) { const path = join(installed, name); writeFileSync(path, rewritePreview2ShimImportSource(readFileSync(path, "utf8"), `../..${MODULE_PLUGIN_ROUTE}/${PREVIEW2_VENDOR_RELATIVE}/`)); }
    writeFileSync(join(installed, EXTENSION_INSTALL_META), JSON.stringify({ extensionId: pluginId, directoryName: row.directory, version: "0.0.0-dev", label: pluginId, extends: row.extends, moduleUrl: `${MODULE_EXTENSION_ROUTE}/${row.directory}/${MODULE_BRIDGE_FILE}`, packageHash: artifactSha256, installedAt: rebuiltAt }) + "\n");
  }
  if (!plugins.some(row => row.pluginId === "cad")) throw Error("The host component cad is not built");
  rmSync(ACTIVATION, { recursive: true, force: true });
  publishActivationReceipt(ACTIVATION, { schema: "semio.dev.activation/v1", variant: "cad", profile: "prototype", plugins: plugins.sort((a, b) => a.pluginId < b.pluginId ? -1 : 1) });
  console.log(`activation ok: ${plugins.map(row => row.pluginId).join(", ")}`);
}

async function engineDeliveries() {
  const E = await load(join(OS, "🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts"));
  return [...E.frameworkOsEngineDeliveriesV1(products, { version: 1, mode: "prototype", facet: "renderer" }), ...E.frameworkOsSelectedEngineDeliveriesV1(products, { version: 1, mode: "prototype", variant: "cad" })] as { id: string; root: string; files: readonly string[] }[];
}

/** 🕸️ Fills every missing web engine package from the newest complete copy a sealed source cut left in the products store; an existing package is never overwritten. */
async function engines(): Promise<void> {
  const cuts = join(products, "c"), safe = join(process.env.HOME!, ".sbc/tools/wasm-packages");
  const font = join(products, "infinite/prototype/fonts/🔤️guestslim-typst-fonts.bin");
  if (!existsSync(font)) { mkdirSync(dirname(font), { recursive: true }); cpSync(join(process.env.HOME!, ".sbc/tools/fonts/🔤️guestslim-typst-fonts.bin"), font); console.log("font seed restored"); }
  for (const row of await engineDeliveries()) {
    const complete = (root: string) => row.files.every(name => existsSync(join(root, name)));
    if (complete(row.root)) { console.log(`engine ${row.id}: present`); continue; }
    if (complete(join(safe, row.id))) { cpSync(join(safe, row.id), row.root, { recursive: true }); console.log(`engine ${row.id}: restored from ${safe}`); continue; }
    const found = (existsSync(cuts) ? readdirSync(cuts) : []).map(name => join(cuts, name, row.root.slice(products.length + 1))).filter(complete).sort((a, b) => statSync(join(b, row.files[0]!)).mtimeMs - statSync(join(a, row.files[0]!)).mtimeMs)[0];
    if (!found) throw Error(`engine ${row.id}: no built package, build it with the engine step`);
    mkdirSync(dirname(row.root), { recursive: true });
    cpSync(found, row.root, { recursive: true });
    console.log(`engine ${row.id}: copied from ${found} (built ${statSync(join(found, row.files[0]!)).mtime.toISOString()})`);
  }
}

/** 🌐️ Prints the NUL-separated environment of the Vite server. */
async function serveEnvironment(): Promise<void> {
  const environment = { SEMIO_PLUGIN: "cad", SEMIO_RENDERER: "react", SEMIO_BUILD_MODE: "prototype", SEMIO_BRAND: "", VITE_SEMIO_PLUGIN: "cad", VITE_SEMIO_RENDERER: "react", VITE_SEMIO_APP_ID: "s.cad.cad@1/*#editor", SEMIO_DEV_SERVE_INSTANCE_ROOT: INSTANCE, SEMIO_PLUGIN_CATALOG: CATALOG, SEMIO_VITE_CACHE_DIRECTORY: join(INSTANCE, "vite"), S_LOCAL_ONLY: "1", S_HUB_URL: "", S_DATA_DIR: join(INSTANCE, "data") };
  mkdirSync(environment.S_DATA_DIR, { recursive: true });
  process.stdout.write(Object.entries(environment).map(([key, value]) => `${key}=${value}`).join("\0") + "\0");
}

/** 🩹️ Adds `workspace = true` rows a half-landed edit of the live tree has not declared yet, in the frozen clone only; in the live tree they are only reported. */
async function manifests(): Promise<void> {
  const skip = new Set([".cache", ".git", "node_modules", "target", ".🧬semio", ".nx", ".venv"]), parsed = new Map<string, any>(), crates = new Map<string, string>(), workspaces: string[] = [], members: string[] = [];
  const toml = (path: string) => parsed.get(path) ?? parsed.set(path, (globalThis as any).Bun.TOML.parse(readFileSync(path, "utf8"))).get(path);
  const walk = (directory: string) => { for (const entry of readdirSync(directory, { withFileTypes: true })) if (entry.isDirectory()) { if (!skip.has(entry.name)) walk(join(directory, entry.name)); } else if (entry.name === "Cargo.toml") { const path = join(directory, entry.name), data = toml(path); if (data.workspace) workspaces.push(path); if (data.package) { members.push(path); crates.set(data.package.name, directory); } } };
  walk(SOURCE);
  const rootOf = (path: string, data: any) => data.package.workspace ? resolve(dirname(path), data.package.workspace, "Cargo.toml") : (() => { for (let at = dirname(path); at.startsWith(SOURCE); at = dirname(at)) { const file = join(at, "Cargo.toml"); if (existsSync(file) && toml(file).workspace) return file; } return undefined; })();
  const missing = new Map<string, Set<string>>();
  for (const path of members) {
    const data = toml(path), used = [data, ...Object.values(data.target ?? {})].flatMap((table: any) => ["dependencies", "dev-dependencies", "build-dependencies"].flatMap(section => Object.entries<any>(table[section] ?? {}).filter(([, value]) => value?.workspace).map(([name]) => name)));
    const root = used.length ? rootOf(path, data) : undefined;
    for (const name of used) if (root && !toml(root).workspace.dependencies?.[name]) (missing.get(root) ?? missing.set(root, new Set()).get(root)!).add(name);
  }
  for (const [root, names] of missing) for (const name of names) {
    const donor = workspaces.find(path => toml(path).workspace.dependencies?.[name]), declared = donor ? toml(donor).workspace.dependencies[name] : undefined;
    const directory = declared?.path ? resolve(dirname(donor!), declared.path) : declared ? undefined : crates.get(name);
    const row = directory ? { ...(typeof declared === "object" ? declared : {}), path: relative(dirname(root), directory) } : typeof declared === "string" ? { version: declared } : declared;
    if (!row) throw Error(`No definition found for workspace dependency ${name} of ${root}`);
    console.log(`${SOURCE === LIVE ? "MISSING in the live tree" : "added to the frozen clone"}: ${name} in ${relative(SOURCE, root)}`);
    if (SOURCE === LIVE) continue;
    const text = readFileSync(root, "utf8") + `\n[workspace.dependencies.${name}]\n` + Object.entries(row).map(([key, value]) => `${key} = ${JSON.stringify(value)}\n`).join("");
    rmSync(root);
    writeFileSync(root, text);
  }
  console.log(`manifests ok: ${[...missing.values()].reduce((sum, set) => sum + set.size, 0)} undeclared rows`);
}

const [command, ...args] = process.argv.slice(2);
if (command === "cargo-arguments") await cargoArguments(args[0]!);
else if (command === "manifests") await manifests();
else if (command === "support") await support();
else if (command === "materialize") await materialize(args[0]!, resolve(args[1]!), args.includes("--commit-descriptor"));
else if (command === "catalog") await catalog();
else if (command === "private-catalog" && args[0]) await privateCatalog(resolve(args[0]), args.includes("--renderer-diagnostic"));
else if (command === "activate") await activate();
else if (command === "engines") await engines();
else if (command === "serve-environment") await serveEnvironment();
else throw Error("Unknown command " + command);
