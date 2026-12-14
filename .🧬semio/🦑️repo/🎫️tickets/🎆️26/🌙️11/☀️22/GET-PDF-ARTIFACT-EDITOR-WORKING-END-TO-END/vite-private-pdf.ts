import { join, resolve } from "node:path";
import { realpathSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { specificOsDevBuildInventoryV1 } from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import { createFrameworkOsDevConfig } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts";
import { playgroundSessionViteAlias, readActivationReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import contribution from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/📘️stdio-pdf/🧬️schema/🔣️.json" with { type: "json" };
import { privatePdfRoot } from "./pdf-private-root.mjs";

const generated = join(import.meta.dir, "🗑️generated");
const assets = privatePdfRoot(generated, process.env.PDF_PRIVATE_ACTIVATION_ROOT);
if (realpathSync(assets) !== join(realpathSync(generated), assets.slice(generated.length + 1))) throw new Error("Private PDF activation must use its physical ticket root");
const activationRoot = join(assets, "activation");
const receipt = readActivationReceipt(activationRoot);
if (receipt.variant !== "stdio-pdf-1-7" || receipt.profile !== "prototype") throw new Error("Private PDF activation has the wrong identity");
const owners = new Set(receipt.plugins.map(row => row.pluginId));
if (!owners.has("stdio") || !owners.has("stdio-pdf") || owners.size !== 2) throw new Error("Private PDF activation must contain exactly its dependency closure");
const inventory = specificOsDevBuildInventoryV1();
const configure = createFrameworkOsDevConfig({
  inventory: { ...inventory, plugins: inventory.plugins.filter(row => owners.has(row.pluginId)), extensions: inventory.extensions.filter(row => owners.has(row.pluginId)), browserHost: () => ({ moduleRoot: join(assets, "modules"), activationRoot, extensionsRoot: join(assets, "extensions") }) },
  brands: [], browserSessionFactories: [], browserEntry: "/@fs/" + resolve(contribution.browserEntry).replaceAll("\\", "/"),
});

export default async function privatePdfConfig(input: Parameters<typeof configure>[0]) {
  const evidence = JSON.parse(await readFile(join(assets, "evidence.json"), "utf8"));
  if (evidence.kind !== "ticket-private-retained-pdf" || !Array.isArray(evidence.modules) || evidence.modules.length !== 2) throw new Error("Private PDF activation evidence is invalid");
  const plugin = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin");
  const { moduleDirectoryName } = await import(join(plugin, "📇️registry/📦️deployment/🟦️.ts"));
  const { activationComponentDigestV1, activationFilesDigest } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts"));
  const { artifactFiles } = await import(join(plugin, "🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts"));
  const { PREVIEW2_VENDOR_RELATIVE } = await import(join(plugin, "🌐️browser-bundle/🕸️imports/🟦️.ts"));
  const dirs = inventory.moduleDirectories;
  for (const id of ["stdio", "stdio-pdf"]) {
    const row = evidence.modules.find((entry: {pluginId: string}) => entry.pluginId === id);
    if (!row || await activationComponentDigestV1(join(assets, "modules", moduleDirectoryName(id, dirs))) !== row.artifactSha256 || receipt.plugins.find(entry => entry.pluginId === id)?.artifactSha256 !== row.artifactSha256) throw new Error("Private PDF activation module changed: " + id);
  }
  if (await activationFilesDigest(artifactFiles(join(assets, "modules", PREVIEW2_VENDOR_RELATIVE))) !== evidence.vendorSha256) throw new Error("Private PDF Preview2 support changed");
  const { MODULE_SHARD_DIRECTORY } = await import(join(plugin, "📇️registry/📦️deployment/🟦️.ts"));
  const { SHARD_WORKER_FILE } = await import(join(plugin, "🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts"));
  const { shardWorkerSource } = await import(join(plugin, "🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts"));
  if (await readFile(join(assets, "modules", MODULE_SHARD_DIRECTORY, SHARD_WORKER_FILE), "utf8") !== shardWorkerSource()) throw new Error("Private PDF shard worker changed");
  const config = await configure(input);
  const session = playgroundSessionViteAlias(join(assets, "sessions"), "stdio-pdf-1-7");
  const aliases = config.resolve?.alias;
  const registrations = Array.isArray(aliases) ? aliases : Object.entries(aliases ?? {}).map(([find, replacement]) => ({ find, replacement }));
  return { ...config, resolve: { ...config.resolve, alias: [session, ...registrations.filter(entry => entry.find !== session.find)] } };
}
