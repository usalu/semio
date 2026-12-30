/** 📇️ Renders the active checkout’s compiled catalog and the GIS playground sessions through registered Bun. */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";

const root = process.cwd();
const checkOnly = process.argv.includes("--check");
const registry = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry";
const importWorkspace = (path: string) => import(pathToFileURL(join(root, path)).href);
const [
  { renderCatalogFiles, catalogOutputInventory, publishCatalogFilesV1, catalogFilesCurrentV1 },
  { CATALOG_RECEIPT_FILE, recordingCatalogViewV1, writeCatalogReceiptV1 },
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

const { discoverCatalogPackages } = await importWorkspace("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts");
const { publicationIncludesPackageV1, publicationPackageRootsV1 } = await importWorkspace(registry + "/📣️publication/🟦️.ts");
const { generateComponentSourceRegistry } = await importWorkspace(registry + "/🔎️discovery/🟦️.ts");
const { installationDirectoryEmoji } = await importWorkspace("🧰️framework/📦️packages/🟦️typescript/🪪️identity/📁️installation/🟦️.ts");
const view = registryCatalogInputView(root, TAXONOMY);
const packages = publicationPackageRootsV1(publication).length ? discoverCatalogPackages(root, TAXONOMY, view).filter(pkg => publicationIncludesPackageV1(publication, pkg.manifestPath)) : [];
const rows = generateComponentSourceRegistry(root, {packages, view}).filter(row => row.directoryName !== undefined);
for (const row of rows) {
 const same = rows.filter(other => other !== row && (other.pluginId === row.pluginId || installationDirectoryEmoji(other.directoryName) === installationDirectoryEmoji(row.directoryName)));
 if (same.length) console.log(JSON.stringify({row, conflicting: same.map(({pluginId, directoryName}) => ({pluginId, directoryName}))}));
}
console.log("checked", rows.length, "candidate owners", rows.filter(row => installationDirectoryEmoji(row.directoryName) === "📹").map(row => row.pluginId));
