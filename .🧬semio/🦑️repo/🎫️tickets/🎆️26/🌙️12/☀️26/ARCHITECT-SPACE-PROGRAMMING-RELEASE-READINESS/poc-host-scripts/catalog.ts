/** 📇️ Renders the clone's component catalog from the staged descriptors: `bun catalog.ts <pluginId>=<moduleDir>...` (run from `<clone>/poc`). */
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
const clone = resolve(import.meta.dirname, "..");
const os = `${clone}/🧰️framework/🛍️products/💻️os/🔨️modules`;
const registry = `${os}/🔌️plugin/📇️registry`;
const { registryCatalogInputView } = await import(`${clone}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts`);
const { registryModuleDirectories } = await import(`${registry}/📖️catalog-view/🟦️.ts`);
const { TAXONOMY, claimOwnedArtifactKinds, compiledComponentFromDescriptorV1, discoverPluginBuildTargets, parseSemioActivatesOn, tomlBlocksAfterHeader } = await import(`${registry}/🔎️discovery/🟦️.ts`);
const { parseDeployedRegistryEntryV1 } = await import(`${registry}/🔎️discovery/🧬️schema/🟦️.ts`);
const { generateWithheldPlaygroundRegistry } = await import(`${registry}/🎮️playground/🔎️discovery/🟦️.ts`);
const { emitPlaygroundsTypeScript, emitTypeScript } = await import(`${registry}/📽️projection/🟦️.ts`);

const { APP_CHANNEL_VERSION: channel } = await import(`${clone}/🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts`);
const modules = new Map(process.argv.slice(2).map((argument) => argument.split("=") as [string, string]));
const all = discoverPluginBuildTargets(clone);
const directories = registryModuleDirectories(all.flatMap((row: any) => (row.directoryName === undefined ? [] : [{ pluginId: row.pluginId, directoryName: row.directoryName }])));
const sources = [...modules.keys()].map((id) => { const row = all.find((entry: any) => entry.pluginId === id); if (!row) throw new Error(`No build target ${id}`); return row; });
const entries = sources.map((source: any) => {
  const folder = modules.get(source.pluginId)!, text = readFileSync(join(folder, "🔣️.json"), "utf8");
  const channels = [...new Set([...text.matchAll(/"appChannelVersion"\s*:\s*(\d+)/gu)].map((match) => Number(match[1])))];
  if (channels.length !== 1 || channels[0] !== channel) throw new Error(`Descriptor of ${source.pluginId} is channel ${channels.join(",") || "none"}, host is ${channel}`);
  const manifest = join(clone, source.cratePath, "Cargo.toml"), component = resolve(clone, source.cratePath, "../..");
  for (const file of ["🔣️.json", "🛂️.descriptor.semio"]) copyFileSync(join(folder, file), join(component, file));
  const authored = tomlBlocksAfterHeader(readFileSync(manifest, "utf8").split("\n"), (line: string) => line === "[package.metadata.semio]")[0]?.join("\n") ?? "";
  return parseDeployedRegistryEntryV1(compiledComponentFromDescriptorV1(source, JSON.parse(text), parseSemioActivatesOn(authored, manifest), manifest));
});
const output = "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated";
const playgrounds = generateWithheldPlaygroundRegistry(clone, sources.map(({ pluginId, cratePath }: any) => ({ code: "stale-channel", pluginId, cratePath, descriptorChannel: 0, hostChannel: 0 })), registryCatalogInputView(clone, TAXONOMY));
for (const [file, text] of [["🧩️plugins/🟦️.ts", emitTypeScript(claimOwnedArtifactKinds(entries), directories, output)], ["🎮️playgrounds/🟦️.ts", emitPlaygroundsTypeScript(playgrounds, output)]] as const) {
  mkdirSync(dirname(join(output, file)), { recursive: true });
  writeFileSync(join(output, file), text);
}
console.log(`catalog: ${entries.map((entry: any) => entry.pluginId).join(", ")}; variants: ${playgrounds.map((row: any) => `${row.variant}[${row.examples.join("|")}]`).join(", ")}`);
