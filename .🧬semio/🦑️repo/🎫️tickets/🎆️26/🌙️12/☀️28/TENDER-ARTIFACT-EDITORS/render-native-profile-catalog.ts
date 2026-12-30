import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

const root = process.cwd();
const registry = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry";
const inventory = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts";
const { registryCatalogInputView } = await import(join(root, inventory));
const { TAXONOMY } = await import(join(root, registry, "🔎️discovery/🟦️.ts"));
const { renderCatalogFiles, catalogFilesCurrentV1, catalogOutputInventory } = await import(join(root, registry, "📽️projection/🟦️.ts"));
const { recordingCatalogViewV1, catalogReceiptCurrentV1, writeCatalogReceiptV1, CATALOG_RECEIPT_FILE } = await import(join(root, registry, "🧾️catalog-receipt/🟦️.ts"));
const { specificCatalogPublicationV1 } = await import(join(root, "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts"));
const publication = specificCatalogPublicationV1((path: string) => readFileSync(join(root, path), "utf8"));
const output = join(root, publication.outputRoot);
const view = registryCatalogInputView(root, TAXONOMY);
const recording = recordingCatalogViewV1(view, root);
const { files, diagnostics } = renderCatalogFiles(root, recording.view, "exclude", publication);
const obsolete = catalogOutputInventory(output).files.filter((name: string) => !(name in files) && name !== CATALOG_RECEIPT_FILE);
const changes = Object.entries<string>(files).filter(([name, content]) => {
    const destination = join(output, name);
    return !existsSync(destination) || readFileSync(destination, "utf8") !== content;
}).map(([name]) => name);
console.log({ changes, obsolete, diagnostics: diagnostics.length });
if (process.argv.includes("--refresh-receipt")) {
    if (!catalogFilesCurrentV1(output, files)) throw new Error("Run the catalog generator before refreshing its receipt.");
    writeCatalogReceiptV1(root, output, recording.observations());
    const fresh = catalogFilesCurrentV1(output, files);
    const receipt = catalogReceiptCurrentV1(root, output, view);
    console.log({ fresh, receipt });
    if (!fresh || !receipt) process.exitCode = 1;
}
