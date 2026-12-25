// 📇️ Renders and publishes the plugin catalog of the build copy without the project graph; adapted from the Nest ticket. Usage (cwd: the copy): bun <this file>
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const root = process.cwd();
const registry = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry";
const importWorkspace = (path) => import(pathToFileURL(join(root, path)).href);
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

const publication = specificCatalogPublicationV1((path) => readFileSync(join(root, path), "utf8"));
const directory = join(root, publication.outputRoot);
const catalog = join(directory, "🔌️plugins.json");
const baseline = readFileSync(catalog, "utf8");
const { view, observations } = recordingCatalogViewV1(registryCatalogInputView(root, TAXONOMY), root);
const { entries, diagnostics, files } = renderCatalogFiles(root, view, "exclude", publication);
const before = new Set(JSON.parse(baseline).map(({ pluginId }) => pluginId));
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

console.log(JSON.stringify({ additions, removals, absentOutputs, changed: changed.length, diagnostics: diagnostics.slice(0, 5) }));
if (!after.has("shooting")) throw Error("Catalog lacks shooting: " + JSON.stringify(diagnostics.find(({ pluginId }) => pluginId === "shooting")));
publishCatalogFilesV1(directory, files);
writeCatalogReceiptV1(root, directory, observations());
if (!catalogFilesCurrentV1(directory, files)) throw Error("Published catalog differs from the current rendering");
console.log("catalog published");
