import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const workspace = process.cwd();
const registry = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry");
const { catalogFilesCurrentV1, publishCatalogFilesV1, renderCatalogFiles } = await import(join(registry, "📽️projection/🟦️.ts"));
const { recordingCatalogViewV1, writeCatalogReceiptV1 } = await import(join(registry, "🧾️catalog-receipt/🟦️.ts"));
const { TAXONOMY } = await import(join(registry, "🔎️discovery/🟦️.ts"));
const { registryCatalogInputView } = await import(join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts"));
const { specificCatalogPublicationV1 } = await import(join(workspace, "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts"));
const publication = specificCatalogPublicationV1((path: string) => readFileSync(join(workspace, path), "utf8"));
assert.equal(publication.outputRoot, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated");
const indexed = recordingCatalogViewV1(registryCatalogInputView(workspace, TAXONOMY), workspace);
const rendered = renderCatalogFiles(workspace, indexed.view, "exclude", publication);
const selection = ["stdio", "stdio-text", "gis", "sourcing", "space"];
for (const pluginId of selection) {
  const match = rendered.entries.filter((entry: { pluginId: string; role: string }) =>
    entry.pluginId === pluginId && entry.role === "plugin");
  assert.equal(match.length, 1, JSON.stringify({ pluginId, diagnostics: rendered.diagnostics }));
}
const destination = join(workspace, publication.outputRoot);
const current = JSON.parse(readFileSync(join(destination, "🔌️plugins.json"), "utf8"));
const nextIds = new Set(rendered.entries.map((row: { pluginId: string }) => row.pluginId));
console.log(JSON.stringify({ output: publication.outputRoot, previousCount: current.length,
  nextCount: rendered.entries.length, selection, diagnostics: rendered.diagnostics,
  withheld: current.filter((row: { pluginId: string }) => !nextIds.has(row.pluginId)).map((row: { pluginId: string }) => row.pluginId),
  outputFiles: Object.keys(rendered.files).length }, null, 2));
if (process.argv[2] === "--publish") {
  publishCatalogFilesV1(destination, rendered.files);
  writeCatalogReceiptV1(workspace, destination, indexed.observations());
  assert.ok(catalogFilesCurrentV1(destination, rendered.files));
}
