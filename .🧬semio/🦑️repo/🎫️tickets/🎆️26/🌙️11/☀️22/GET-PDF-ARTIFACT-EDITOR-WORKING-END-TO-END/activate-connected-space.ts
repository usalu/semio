import { cp, mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { createReadStream } from "node:fs";
import { dirname, join } from "node:path";
import { createHash } from "node:crypto";

/** 🧭️ Stages the real hosted Space and PDF dependency closure in a private prototype. */
const root = process.cwd();
const generated = join(import.meta.dir, "🗑️generated");
const spaceOnly = process.argv[2] === "--space-only";
if (process.argv.length > 3 || (process.argv[2] && !spaceOnly)) throw new Error("Expected no argument or --space-only");
const os = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules");
const plugin = join(os, "🔌️plugin");
const dev = join(os, "🧑‍💻dev/♻️activation");
const bundles = join(plugin, "🌐️browser-bundle");
const materialization = join(bundles, "🏗️materialization");
const { transpilePluginComponentModulesAsync, rewritePreview2ShimImports } = await import(join(materialization, "🟦️.ts"));
const { pluginComponentBridgeSource } = await import(join(materialization, "🌉️component-bridge-source/🟦️.ts"));
const { hostShimSource } = await import(join(materialization, "🪢️host-shim-source/🟦️.ts"));
const { shardWorkerSource } = await import(join(materialization, "🧵️shard-worker-source/🟦️.ts"));
const { PLUGIN_HOST_SHIM_FILE, SHARD_WORKER_FILE } = await import(join(materialization, "🧾️contract/🟦️.ts"));
const { PREVIEW2_VENDOR_RELATIVE } = await import(join(bundles, "🕸️imports/🟦️.ts"));
const { PLUGIN_DESCRIPTOR_PROBE_SOURCE, finalizePluginDescriptor } = await import(join(bundles, "🛂️descriptor/🟦️.ts"));
const { MODULE_BRIDGE_FILE, MODULE_SHARD_DIRECTORY, moduleDirectoryName } = await import(join(plugin, "📇️registry/📦️deployment/🟦️.ts"));
const { closeProjectedPluginV1, readGeneratedCatalogProjection, registryModuleDirectories } = await import(join(plugin, "📇️registry/📖️catalog-view/🟦️.ts"));
const { renderPlaygroundSessionTypeScript } = await import(join(plugin, "📇️registry/🎮️playground/🧭️session/🟦️.ts"));
const { nextActivationReceipt, publishActivationReceipt, playgroundSessionStagedOutputPath } = await import(join(dev, "🟦️.ts"));
const { activationComponentDigestV1 } = await import(join(dev, "🔖️identity/🟦️.ts"));
const { exactSpaceCreateArtifactArgs } = await import(join(root, "✏️s/🧑‍💻dev/🧩️catalog/🌐️browser-host/🏗️staging/🟦️.ts"));
const catalog = readGeneratedCatalogProjection(join(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"));
const variant = catalog.playgrounds.find((row: { variant: string }) => row.variant === "s");
if (variant?.pluginId !== "space" || !catalog.entries.some((row: { pluginId: string; host?: unknown }) => row.pluginId === "space" && row.host)) {
  throw new Error("The authored s playground does not identify the hosted Space program");
}
const directories = registryModuleDirectories(catalog.entries);
const pdfClosure = spaceOnly ? [] : closeProjectedPluginV1("stdio-pdf", catalog.entries, undefined);
if (!spaceOnly && (!pdfClosure.includes("stdio") || !pdfClosure.includes("stdio-pdf"))) {
  throw new Error("The hosted PDF declaration must resolve its Stdio dependency");
}
const closure = new Set(["space", ...pdfClosure]);
const entries = catalog.entries.filter((row: { pluginId: string }) => closure.has(row.pluginId));
const pdfDirectory = moduleDirectoryName("stdio-pdf", directories);
const shared = join(root, ".cache/b/p/m/browser/prototype/modules");
const candidate = await mkdtemp(join(generated, "s-local-"));
const modules = join(candidate, "modules");
const activation = join(candidate, "activation");
const vendor = join(modules, PREVIEW2_VENDOR_RELATIVE);
await mkdir(modules, { recursive: true });
await mkdir(join(candidate, "extensions"));
await mkdir(dirname(vendor), { recursive: true });
await cp(join(shared, PREVIEW2_VENDOR_RELATIVE), vendor, { recursive: true });
const installed = [];
if (!spaceOnly) {
  const pdfSource = join(shared, pdfDirectory);
  const pdf = join(modules, pdfDirectory);
  const digest = await activationComponentDigestV1(pdfSource);
  await cp(pdfSource, pdf, { recursive: true });
  if (await activationComponentDigestV1(pdf) !== digest) throw new Error("The installed PDF module changed during the isolated copy");
  installed.push({ pluginId: "stdio-pdf", artifactSha256: digest });
}
await mkdir(join(modules, MODULE_SHARD_DIRECTORY), { recursive: true });
await writeFile(join(modules, MODULE_SHARD_DIRECTORY, SHARD_WORKER_FILE), shardWorkerSource());
const staged = [];
for (const entry of entries.filter((row: { pluginId: string }) => row.pluginId !== "stdio-pdf")) {
  const { pluginId, wasmOut } = entry;
  const wasmRoot = (await readFile(join(generated, `connected-${pluginId}-wasm-dir.txt`), "utf8")).trim();
  const wasm = join(wasmRoot, wasmOut);
  const base = wasmOut.replace(/\.wasm$/u, "");
  const output = join(modules, moduleDirectoryName(pluginId, directories));
  const stripped = join(candidate, `${pluginId}.wasm`);
  const strip = Bun.spawnSync(["node", join(import.meta.dir, "strip-component-names.mjs"), wasm, stripped], { stdout: "inherit", stderr: "inherit" });
  if (strip.exitCode !== 0) throw new Error(`The compiled ${pluginId} component could not be staged`);
  await mkdir(output, { recursive: true });
  await writeFile(join(output, PLUGIN_HOST_SHIM_FILE), hostShimSource());
  await transpilePluginComponentModulesAsync(stripped, output, base, { repoRoot: root, mode: "prototype", environment: process.env, preview2VendorDir: vendor });
  rewritePreview2ShimImports(join(output, `${base}.js`), vendor);
  const probe = Bun.spawnSync(["node", "--experimental-wasm-jspi", "--input-type=module", "--eval", PLUGIN_DESCRIPTOR_PROBE_SOURCE, join(output, `${base}.js`)], { cwd: root, stdout: "pipe", stderr: "inherit", maxBuffer: 16 * 1024 * 1024 });
  if (probe.exitCode !== 0) throw new Error(`The compiled ${pluginId} browser component did not describe itself`);
  const description = finalizePluginDescriptor(Buffer.from(probe.stdout.toString().trim(), "base64"), pluginId);
  if (pluginId === "space" && !exactSpaceCreateArtifactArgs(JSON.parse(description.json))) {
    throw new Error("The Space browser component must own the declared artifact creation action");
  }
  await writeFile(join(output, "🛂️.descriptor.semio"), description.pack);
  await writeFile(join(output, "🔣️.json"), description.json);
  await writeFile(join(output, MODULE_BRIDGE_FILE), pluginComponentBridgeSource(base));
  const component = createHash("sha256");
  for await (const chunk of createReadStream(wasm)) component.update(chunk);
  staged.push({
    pluginId, artifactSha256: await activationComponentDigestV1(output),
    componentSha256: component.digest("hex"),
    descriptorSha256: createHash("sha256").update(description.pack).digest("hex"),
  });
}
const artifacts = [...staged.map(({ pluginId, artifactSha256 }) => ({ pluginId, artifactSha256 })), ...installed];
publishActivationReceipt(activation, nextActivationReceipt("s", "prototype", artifacts));
const session = playgroundSessionStagedOutputPath(join(candidate, "sessions"), "s");
await mkdir(dirname(session), { recursive: true });
await writeFile(session, renderPlaygroundSessionTypeScript("s", { ...catalog, entries }));
await writeFile(join(candidate, "evidence.json"), JSON.stringify({ compiled: staged, activated: artifacts }, null, 2));
await writeFile(join(generated, spaceOnly ? "connected-space-only-activation-root" : "connected-activation-root"), candidate);
console.log(`Activated s prototype with ${artifacts.map(row => row.pluginId).join(", ")} in ${candidate}`);
