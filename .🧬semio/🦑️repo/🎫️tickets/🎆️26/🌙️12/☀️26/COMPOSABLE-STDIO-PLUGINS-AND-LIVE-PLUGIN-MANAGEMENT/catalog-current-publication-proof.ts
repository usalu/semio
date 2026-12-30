import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { parseComponentSourceOwnerV1, parseCompiledComponentOwnerV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
import { specificCatalogPublicationV1 } from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts";
import { publicationIncludesPackageV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📣️publication/🟦️.ts";

const workspace = resolve(import.meta.dirname, "../../../../../../..");
const publication = specificCatalogPublicationV1(path => readFileSync(join(workspace, path), "utf8"));
const read = (file: string) => JSON.parse(readFileSync(join(workspace, publication.outputRoot, file), "utf8")) as { pluginId: string; cratePath: string }[];
const current = read("🔌️plugins.json");
const sources = read("🗂️sources.json");
const required = ["stdio", "stdio-text", "stdio-image", "stdio-media", "stdio-video", "stdio-cad", "stdio-bim", "stdio-mesh", "stdio-pdf", "stdio-office", "stdio-documents", "stdio-semio", "stdio-binary", "gis", "cad", "animate"];
const records = sources.map(row => {
  const relativeManifest = row.cratePath + "/Cargo.toml";
  assert(publicationIncludesPackageV1(publication, relativeManifest));
  const manifest = join(workspace, relativeManifest);
  const source = parseComponentSourceOwnerV1(manifest, workspace);
  assert.equal(source.pluginId, row.pluginId);
  let diagnostic: string | undefined;
  try { parseCompiledComponentOwnerV1(manifest, workspace); }
  catch (error) { diagnostic = error instanceof Error ? error.message : String(error); }
  return { pluginId: row.pluginId, published: current.some(entry => entry.pluginId === row.pluginId), admitted: diagnostic === undefined, diagnostic };
});
assert(required.every(pluginId => records.some(row => row.pluginId === pluginId)), "The exact publication scope must contain every selected source owner");
const result = {
  sourceCount: sources.length,
  currentlyPublished: current.length,
  individuallyAdmissible: records.filter(row => row.admitted).length,
  requiredWithheld: records.filter(row => required.includes(row.pluginId) && !row.admitted).length,
  records,
};
writeFileSync(join(import.meta.dirname, "🗑️generated", "catalog-current-projection.json"), JSON.stringify(result, null, 2) + "\n");
const { records: _, ...summary } = result;
console.log(JSON.stringify(summary));
