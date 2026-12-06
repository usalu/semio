import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

const ids = ["sourcing", "sourcing-module-beams", "sourcing-module-slabs", "sourcing-module-windows"];
const hash = (data: string | Buffer) => createHash("sha256").update(data).digest("hex");
const hex = /^[a-f0-9]{64}$/;
const root = process.cwd();
const dev = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev");
const plugin = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin");
const ingress = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs";
let phase = "baseline";

async function observe() {
  const baseline = JSON.parse(await readFile(join(import.meta.dir, "🗑️generated/sourcing-dev-browser.json"), "utf8"));
  assert.equal(baseline.url, "http://127.0.0.1:58785/");
  assert.deepEqual(baseline.activated.map((row: any) => row.pluginId).sort(), ids);
  assert.ok(baseline.activated.every((row: any) => hex.test(row.artifactSha256)));
  phase = "imports";
  const policy = JSON.parse(await readFile(join(root, "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🔣️.json"), "utf8"));
  process.env.SEMIO_PLUGIN_CATALOG ??= join(root, policy.outputRoot);
  const { developmentRuntimeRoot, builtPluginModulesRootIn, readActivationReceipt } = await import(join(dev, "♻️activation/🟦️.ts"));
  const { activationComponentDigestV1, activationFilesDigest } = await import(join(dev, "♻️activation/🔖️identity/🟦️.ts"));
  const { artifactFiles } = await import(join(plugin, "📦️packages/🦀️rust/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts"));
  const { PREVIEW2_VENDOR_RELATIVE } = await import(join(plugin, "🌐️browser-bundle/🕸️imports/🟦️.ts"));
  const { MODULE_SHARD_DIRECTORY, moduleDirectoryName } = await import(join(plugin, "📇️registry/📦️deployment/🟦️.ts"));
  const { runtimeCatalogBuildInventoryV1 } = await import(join(plugin, "📇️registry/📖️catalog-view/🟦️.ts"));
  const { frameworkOsViteArtifactPathsV1 } = await import(join(dev, "🏗️builder/🌐️vite/📥️artifacts/🟦️.ts"));
  const { repositoryCachePartitionRootDataV1 } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts"));
  const { FONT_ASSET } = await import(join(root, "🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/🟦️.ts"));
  const modules = builtPluginModulesRootIn(root, "prototype");
  const activation = join(developmentRuntimeRoot(root, "sourcing", "prototype", "react"), "activation");
  phase = "receipt";
  const receipt = readActivationReceipt(activation);
  assert.equal(receipt.variant, "sourcing"); assert.equal(receipt.profile, "prototype");
  assert.deepEqual(receipt.plugins.map((row: any) => row.pluginId).sort(), ids);
  phase = "support";
  const files = new Map<string, string>();
  for (const dir of [PREVIEW2_VENDOR_RELATIVE, MODULE_SHARD_DIRECTORY]) for (const [name, path] of artifactFiles(join(modules, dir))) files.set(join(dir, name), path);
  files.set(FONT_ASSET, join(frameworkOsViteArtifactPathsV1(repositoryCachePartitionRootDataV1(root, "products"), "prototype").fonts, FONT_ASSET));
  const signal = AbortSignal.timeout(60000), support = await activationFilesDigest(files, signal);
  const directories = runtimeCatalogBuildInventoryV1().moduleDirectories;
  phase = "components";
  const current: Record<string, string> = {}, recorded: Record<string, string> = {}, previous: Record<string, string> = {};
  for (const row of receipt.plugins) {
    phase = `component-source-${row.pluginId}`;
    assert.ok(row.sourceContentSha256 && hex.test(row.sourceContentSha256));
    phase = `component-digest-${row.pluginId}`;
    current[row.pluginId] = await activationComponentDigestV1(join(modules, moduleDirectoryName(row.pluginId, directories)), signal);
    recorded[row.pluginId] = row.artifactSha256;
    previous[row.pluginId] = baseline.activated.find((item: any) => item.pluginId === row.pluginId).artifactSha256;
    phase = `component-receipt-${row.pluginId}`;
    assert.equal(hash(support + current[row.pluginId]), recorded[row.pluginId]);
  }
  phase = "ingress";
  const source = hash(await readFile(join(root, ingress)));
  const manifest = JSON.parse(await readFile(join(modules, moduleDirectoryName("sourcing", directories), "🧾️sources.json"), "utf8"));
  const rows = manifest.rows.filter((row: unknown[]) => row[0] === ingress);
  assert.equal(rows.length, 1); assert.equal(rows[0][1], source);
  assert.equal(hash(await readFile(join(root, ingress))), source);
  assert.deepEqual(readActivationReceipt(activation), receipt);
  return { verified: true, fresh: current.sourcing !== previous.sourcing, ingress: source, support, current, receipt: recorded, baseline: previous };
}

async function observeSourcingBootVerdicts() {
  phase = "boot-imports";
  const policy = JSON.parse(await readFile(join(root, "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🔣️.json"), "utf8"));
  process.env.SEMIO_PLUGIN_CATALOG ??= join(root, policy.outputRoot);
  const { playgroundComponentClosureV1 } = await import(join(plugin, "🏗️build/🧩️driver-stages/🟦️.ts"));
  const { builtPluginModulesRootIn, preparedComponentVerdict } = await import(join(dev, "♻️activation/🟦️.ts"));
  const { stagedComponentFacts } = await import(join(dev, "♻️activation/🔍️freshness/🟦️.ts"));
  const { moduleDirectoryName } = await import(join(plugin, "📇️registry/📦️deployment/🟦️.ts"));
  const { runtimeCatalogBuildInventoryV1 } = await import(join(plugin, "📇️registry/📖️catalog-view/🟦️.ts"));
  const modules = builtPluginModulesRootIn(root, "prototype");
  const boot = [...playgroundComponentClosureV1("sourcing", "boot")].sort() as string[];
  assert.ok(boot.length > 0 && boot.length <= 64 && boot.every(id => /^[a-z0-9-]{1,64}$/.test(id)));
  phase = "boot-verdicts";
  const verdicts = boot.map(id => {
    const facts = stagedComponentFacts(modules, id, root);
    const verdict = preparedComponentVerdict(facts, {});
    return { id, kind: verdict.kind, reason: verdict.detail?.slice(0, 256) ?? null };
  });
  phase = "boot-ingress";
  const source = hash(await readFile(join(root, ingress)));
  let manifestMatch = false;
  try {
    const directory = moduleDirectoryName("sourcing", runtimeCatalogBuildInventoryV1().moduleDirectories);
    const manifest = JSON.parse(await readFile(join(modules, directory, "🧾️sources.json"), "utf8"));
    const rows = manifest.rows.filter((row: unknown[]) => row[0] === ingress);
    manifestMatch = rows.length === 1 && rows[0][1] === source;
  } catch { manifestMatch = false; }
  assert.equal(hash(await readFile(join(root, ingress))), source);
  return { verdicts, ingress: source, ingressManifestMatch: manifestMatch };
}

const mode = process.argv[2];
if (mode !== undefined && mode !== "boot") { console.error("Unknown observation mode"); process.exitCode = 2; }
else (mode === "boot" ? observeSourcingBootVerdicts() : observe()).then(value => console.log(JSON.stringify(value))).catch(() => { console.error(`Artifact observation refused or unavailable: ${phase}`); process.exitCode = 1; });
