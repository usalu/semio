import { mkdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { readRequiredCatalogProjectionV1 } from "@semio-tech/plugin-registry/catalog-view";
import { playgroundSessionPublicationV1 } from "@semio-tech/plugin-registry/playground/session";

const root = process.cwd();
const variant = "stdio-xlsx";
const catalog = process.env.XLSX_PANE_CATALOG || join(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated");
const plugin = join(process.env.XLSX_PANE_TOOLS || root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin");
const browser = join(root, ".cache/b/p/m/browser/prototype");
const { prototypeSelectionFromCatalogV1 } = await import(join(plugin, "🏗️build/🧩️driver-stages/📸️plan/🧩️prototype/📋️selection.ts"));
const { compiledComponentFromDescriptorV1, parsePrototypeComponentSourceOwnerV1 } = await import(join(plugin, "📇️registry/🔎️discovery/🟦️.ts"));
const { decodeRegistryDescriptorV1 } = await import(join(plugin, "📇️registry/🧬️schema/🟦️.ts"));
const { parseDeployedRegistryEntryV1 } = await import(join(plugin, "📇️registry/🔎️discovery/🧬️schema/🟦️.ts"));
const selected = prototypeSelectionFromCatalogV1(root, { variant, profile: "prototype" }, catalog);
if (!selected) throw Error("The generated catalog has no XLSX prototype selection");

const manifest = resolve(root, selected.manifest);
const owner = parsePrototypeComponentSourceOwnerV1(manifest, root, selected);
if (!owner.directoryName) throw Error("Missing XLSX prototype deployment directory");
const original = readRequiredCatalogProjectionV1(catalog);
const originalEntry = original.entries.find(entry => entry.pluginId === owner.pluginId);
if (!originalEntry || originalEntry.packageId !== owner.packageId || originalEntry.directoryName !== owner.directoryName) {
  throw Error("The generated catalog has a different Stdio Office owner");
}
const buildCatalogFile = process.argv[2];
if (buildCatalogFile) {
  const entries = original.entries.map(entry => entry.pluginId === owner.pluginId ? { ...entry, ...owner } : entry);
  writeFileSync(buildCatalogFile, JSON.stringify(entries));
  process.exit(0);
}
const descriptorPath = join(browser, "modules", owner.directoryName, "🔣️.json");
const descriptor = decodeRegistryDescriptorV1(readFileSync(descriptorPath), descriptorPath);
const appIds = (descriptor.manifest as { apps?: readonly { id: string }[] }).apps?.map(app => app.id) ?? [];
const expected = new Set<string>(selected.apps.flatMap((id: string) => [id, id.replace(/#editor$/u, "#viewer")]));
if (appIds.length !== expected.size || new Set(appIds).size !== expected.size || appIds.some(id => !expected.has(id))) {
  throw Error("The published descriptor has a different XLSX application roster");
}

const alternate = parseDeployedRegistryEntryV1(compiledComponentFromDescriptorV1(owner, descriptor, [], manifest));
const entries = original.entries.map(entry => entry.pluginId === alternate.pluginId ? alternate : entry);
const playgrounds = original.playgrounds.filter(row => row.pluginId !== alternate.pluginId || selected.variants.includes(row.variant));
for (const row of playgroundSessionPublicationV1(variant, { entries, playgrounds })) {
  const file = join(browser, "sessions", variant, row.path);
  mkdirSync(dirname(file), { recursive: true });
  const temporary = `${file}.tmp-${process.pid}`;
  writeFileSync(temporary, row.text, { flag: "wx" });
  renameSync(temporary, file);
}
