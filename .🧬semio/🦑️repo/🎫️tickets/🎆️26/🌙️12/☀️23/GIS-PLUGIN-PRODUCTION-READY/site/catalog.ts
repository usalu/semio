/** 📇️ Renders the active checkout’s compiled catalog and the GIS playground sessions through registered Bun. */
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { catalogOutputV1 } from "./catalog-output.mjs";

const root = process.cwd();
const checkOnly = process.argv.includes("--check");
const registry = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry";
const importWorkspace = (path: string) => import(pathToFileURL(join(root, path)).href);
const [
  { renderCatalogFiles, catalogOutputInventory, publishCatalogFilesV1, catalogFilesCurrentV1 },
  { CATALOG_RECEIPT_FILE, recordingCatalogViewV1, writeCatalogReceiptV1, catalogReceiptCurrentV1 },
  { TAXONOMY },
  { registryCatalogInputView },
  { specificCatalogPublicationV1 },
] = await Promise.all([
  importWorkspace(registry + "/📽️projection/🟦️.ts"),
  importWorkspace(registry + "/🧾️catalog-receipt/🟦️.ts"),
  importWorkspace(registry + "/🔎️discovery/🟦️.ts"),
  importWorkspace("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts"),
  importWorkspace("✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts"),
]);

const publication = specificCatalogPublicationV1((path: string) => readFileSync(join(root, path), "utf8"));
const scopedOutput = await catalogOutputV1(process.argv.slice(2), fileURLToPath(new URL("../🗑️generated/", import.meta.url)));
const directory = scopedOutput ?? join(root, publication.outputRoot);
const catalog = join(directory, "🔌️plugins.json");
const baseline = existsSync(catalog) ? JSON.parse(readFileSync(catalog, "utf8")) : [];
const { view, observations } = recordingCatalogViewV1(registryCatalogInputView(root, TAXONOMY), root);
const { entries, diagnostics, files } = renderCatalogFiles(root, view, "exclude", publication);
const before = new Set(baseline.map(({ pluginId }) => pluginId));
const after = new Set(entries.map(({ pluginId }) => pluginId));
const additions = [...after].filter((id) => !before.has(id));
const removals = [...before].filter((id) => !after.has(id));
const absentOutputs = catalogOutputInventory(directory).files.filter((name) =>
  name !== CATALOG_RECEIPT_FILE && !Object.hasOwn(files, name),
);
const changed = Object.entries(files).filter(([name, data]) => {
  const path = join(directory, name);
  return !existsSync(path) || readFileSync(path, "utf8") !== data;
}).map(([name]) => name);

const requiredPlugins = ["gis", "stdio"];
console.log(JSON.stringify({ additions, removals, absentOutputs, changed: changed.length, diagnostics: diagnostics.filter(({ pluginId }) => requiredPlugins.includes(pluginId)) }));
const missingPlugins = requiredPlugins.filter((id) => !after.has(id));
if (missingPlugins.length) throw Error(`Catalog lacks ${missingPlugins.join(", ")}`);
const [{ buildPlaygroundSession, renderPlaygroundSessionTypeScript }, { parseDeployedRegistryEntryV1 }] = await Promise.all([
  importWorkspace(registry + "/🎮️playground/🧭️session/🟦️.ts"),
  importWorkspace(registry + "/🔎️discovery/🧬️schema/🟦️.ts"),
]);
const projection = {
  entries: JSON.parse(files["🔌️plugins.json"]).map((row: unknown) => parseDeployedRegistryEntryV1(row)),
  playgrounds: JSON.parse(files["🎠️playgrounds.json"]),
};
const variants = ["gis2d", "gis3d"].map((variant) => {
  const session = buildPlaygroundSession(variant, projection);
  const plugins = session.plugins.map(({ pluginId }: { pluginId: string }) => pluginId);
  if (session.registryPluginId !== "gis" || requiredPlugins.some((id) => !plugins.includes(id))) {
    throw Error(`Incomplete GIS session ${variant}: ${plugins.join(", ")}`);
  }
  const gis = session.plugins.find(({ pluginId }) => pluginId === "gis");
  const stdio = session.plugins.find(({ pluginId }) => pluginId === "stdio");
  if (!gis?.dependencies.some(({ pluginId }) => pluginId === "stdio") ||
      !stdio?.activationEvents.includes("on-artifact-kind:s.stdio.md")) {
    throw Error(`Invalid Stdio dependency or Markdown activation in GIS session ${variant}`);
  }
  renderPlaygroundSessionTypeScript(variant, projection);
  return `${variant} (${plugins.join(", ")})`;
});

console.log("catalog and sessions rendered", variants.join(", "));
if (!checkOnly) {
  publishCatalogFilesV1(directory, files);
  writeCatalogReceiptV1(root, directory, observations());
  if (!catalogFilesCurrentV1(directory, files) || !catalogReceiptCurrentV1(root, directory, registryCatalogInputView(root, TAXONOMY))) throw Error("Published catalog or receipt differs from the current rendering");
  console.log("catalog published");
}
