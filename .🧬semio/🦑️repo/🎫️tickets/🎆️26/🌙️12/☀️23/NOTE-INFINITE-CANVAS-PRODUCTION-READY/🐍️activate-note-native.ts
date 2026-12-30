import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

/** 🧾️ Graph-free activation of the note component built by `repo components describe note --facet browser --profile prototype`: the official
 * staged-component verdicts, digests, receipt and session, over a catalog discovered from the described descriptor into this ticket's generated folder.
 * Usage: `repo tools exec --light bun -- <this file> [release] [--plan]` from the workspace root; `--plan` stops before reading built browser modules.
 * @see ./📓️note-verify.md */

const root = process.cwd(), variant = "note", profile = process.argv.includes("release") ? "release" : "prototype";
const catalogRoot = join(import.meta.dir, "🗑️generated", "catalog");
process.env.SEMIO_PLUGIN_CATALOG = catalogRoot;
const os = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules");
const plugin = join(os, "🔌️plugin"), activation = join(os, "🧑‍💻dev/♻️activation");

const { generatePluginRegistry } = await import(join(plugin, "📇️registry/🔎️discovery/🟦️.ts"));
const { parseProjectedPlaygroundV1, registryModuleDirectories } = await import(join(plugin, "📇️registry/📖️catalog-view/🟦️.ts"));
const { buildPlaygroundSession, renderPlaygroundSessionTypeScript } = await import(join(plugin, "📇️registry/🎮️playground/🧭️session/🟦️.ts"));

const entries = generatePluginRegistry(root, { filterPlaygroundPlugin: variant });
const rows = JSON.parse(readFileSync(join(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json"), "utf8")) as Record<string, unknown>[];
const found = rows.find(row => row.variant === variant);
if (!found) throw new Error("note playground row is missing");
const { devContribution, compositionConfigPath, ...row } = found;
const playgrounds = [parseProjectedPlaygroundV1(row)];
const projection = { entries, playgrounds };
const session = buildPlaygroundSession(variant, projection);
const catalogFiles = { "🔌️plugins.json": `${JSON.stringify(entries, null, 2)}\n`, "🎠️playgrounds.json": `${JSON.stringify(playgrounds, null, 2)}\n` };
mkdirSync(catalogRoot, { recursive: true });
for (const [name, text] of Object.entries(catalogFiles)) writeFileSync(join(catalogRoot, name), text);
console.log(`catalog ${catalogRoot}: ${entries.map((entry: { pluginId: string }) => entry.pluginId).join(", ")}; session plugins: ${session.plugins.map((entry: { pluginId: string }) => entry.pluginId).join(", ")}`);
if (process.argv.includes("--plan")) process.exit(0);

const { builtPluginModulesRootIn, developmentRuntimeRoot, playgroundSessionsRootV1, playgroundSessionStagedOutputPath, activationSourceFreshnessDirectory, preparedComponentVerdict, nextActivationReceipt, readActivationReceipt, publishActivationReceipt, ACTIVATION_RECEIPT_FILE } = await import(join(activation, "🟦️.ts"));
const { collectActivationArtifactsV1, activationSupportDigestV1 } = await import(join(activation, "🔖️identity/🟦️.ts"));
const { stagedComponentFacts } = await import(join(activation, "🔍️freshness/🟦️.ts"));
const { MODULE_BRIDGE_FILE, moduleDirectoryName, componentOwnerRootV1 } = await import(join(plugin, "📇️registry/📦️deployment/🟦️.ts"));
const { artifactFiles } = await import(join(plugin, "📦️packages/🦀️rust/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts"));
const { FONT_ASSET } = await import(join(root, "🧰️framework/🔨️modules/🖼️canvas/📦️packages/🟦️typescript/🔤️fonts/🟦️.ts"));
const { fontAssetPublicationRootV1 } = await import(join(root, "🧰️framework/🔨️modules/🖼️canvas/📦️packages/🟦️typescript/🔤️fonts/📦️publication/🟦️.ts"));
const { repositoryCachePartitionRootDataV1 } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts"));

const moduleRoot = builtPluginModulesRootIn(root, profile), directories = registryModuleDirectories(entries), signal = new AbortController().signal;
const components = entries.map((entry: { pluginId: string; role: string; cratePath: string }) => {
  if (entry.role === "extension") throw new Error(`extension ${entry.pluginId} needs the managed installation route`);
  const directory = join(moduleRoot, moduleDirectoryName(entry.pluginId, directories));
  if (!existsSync(join(directory, MODULE_BRIDGE_FILE))) throw new Error(`no built browser module at ${directory}: run sh 🔒️describe-note-held.sh describe first`);
  const verdict = preparedComponentVerdict(stagedComponentFacts(moduleRoot, entry.pluginId, root), {});
  if (verdict.kind !== "prepared") throw new Error(`built module ${entry.pluginId} is ${verdict.kind}: ${JSON.stringify(verdict)}`);
  return { entry, directory };
});
const fontAsset = join(fontAssetPublicationRootV1(repositoryCachePartitionRootDataV1(root, "products"), profile), FONT_ASSET);
if (!existsSync(fontAsset)) throw new Error(`no published font pack at ${fontAsset}`);
const supportDigest = await activationSupportDigestV1(moduleRoot, fontAsset, signal);
const runtime = developmentRuntimeRoot(root, variant, profile, "react"), receiptRoot = join(runtime, "activation");
const completed = await collectActivationArtifactsV1(components.map(({ entry, directory }: { entry: { pluginId: string; cratePath: string }; directory: string }) => ({ pluginId: entry.pluginId, files: artifactFiles(directory), sourceRoot: join(root, componentOwnerRootV1(entry.cratePath)), freshnessDirectory: activationSourceFreshnessDirectory(runtime, entry.pluginId) })), supportDigest, signal);
const previous = existsSync(join(receiptRoot, ACTIVATION_RECEIPT_FILE)) ? readActivationReceipt(receiptRoot) : undefined;

const sessionRoot = playgroundSessionsRootV1(root, profile), sessionPath = playgroundSessionStagedOutputPath(sessionRoot, variant);
const sessionFiles: Record<string, string> = { ...catalogFiles, "🎮️playground-session/🟦️.ts": renderPlaygroundSessionTypeScript(variant, projection) };
mkdirSync(dirname(sessionPath), { recursive: true });
for (const [name, text] of Object.entries(sessionFiles)) writeFileSync(join(sessionRoot, variant, name), text);
writeFileSync(join(sessionRoot, variant, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: `playground-session:${variant}`, files: Object.keys(sessionFiles).sort() }));
const changed = publishActivationReceipt(receiptRoot, nextActivationReceipt(variant, profile, completed, previous));
console.log(`activated ${variant} react ${profile}: ${completed.length} component(s) at ${receiptRoot} (${changed ? "changed" : "unchanged"})`);
