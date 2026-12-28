/** 📇️ Renders the active checkout’s compiled catalog and the GIS playground sessions through registered Bun. */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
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
const [{ buildPlaygroundSession, renderPlaygroundSessionTypeScript }, { parseDeployedRegistryEntryV1 }, activation] = await Promise.all([
  importWorkspace(registry + "/🎮️playground/🧭️session/🟦️.ts"),
  importWorkspace(registry + "/🔎️discovery/🧬️schema/🟦️.ts"),
  importWorkspace("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts"),
]);
const onDemand = new Set(["stdio"]);
const projection = {
  entries: JSON.parse(files["🔌️plugins.json"]).map((row: unknown) => parseDeployedRegistryEntryV1(row)).filter(({ pluginId }: { pluginId: string }) => !onDemand.has(pluginId)).map((row: { dependsOn: readonly string[] }) => ({ ...row, dependsOn: row.dependsOn.filter((id) => !onDemand.has(id)) })),
  playgrounds: JSON.parse(files["🎠️playgrounds.json"]),
};
const variants = ["gis2d", "gis3d"].map((variant) => {
  const session = buildPlaygroundSession(variant, projection);
  const plugins = session.plugins.map(({ pluginId }: { pluginId: string }) => pluginId);
  if (session.registryPluginId !== "gis" || !plugins.includes("gis") || plugins.some((id: string) => onDemand.has(id))) {
    throw Error(`Wrong plugins in the GIS session ${variant}: ${plugins.join(", ")}`);
  }
  return { variant, plugins, content: renderPlaygroundSessionTypeScript(variant, projection) };
});

if (checkOnly) {
  console.log("catalog and sessions rendered", variants.map(({ variant, plugins }) => `${variant} (${plugins.join(", ")})`).join(", "));
} else {
  publishCatalogFilesV1(directory, files);
  writeCatalogReceiptV1(root, directory, observations());
  if (!catalogFilesCurrentV1(directory, files) || !catalogReceiptCurrentV1(root, directory, registryCatalogInputView(root, TAXONOMY))) throw Error("Published catalog or receipt differs from the current rendering");
  console.log("catalog published");
  const deployed = join(directory, "🧩️plugins/🟦️.ts");
  writeFileSync(deployed, readFileSync(deployed, "utf8").split("\n").filter((line) => !line.trimStart().startsWith("{ pluginId: ") || line.trimStart().startsWith('{ pluginId: "gis",')).map((line) => line.trimStart().startsWith('{ pluginId: "gis",') ? line.replace(/dependsOn: \[[^\]]*\]/, "dependsOn: []") : line).join("\n"));
  const sessions = activation.playgroundSessionsRootV1(root, "release");
  for (const { variant, content } of variants) {
    const path = activation.playgroundSessionStagedOutputPath(sessions, variant);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, content);
    writeFileSync(join(sessions, variant, "🔌️plugins.json"), JSON.stringify(projection.entries.filter(({ pluginId }: { pluginId: string }) => pluginId === "gis")));
    writeFileSync(join(sessions, variant, "🎠️playgrounds.json"), files["🎠️playgrounds.json"]);
    console.log("session published", path);
  }
}
