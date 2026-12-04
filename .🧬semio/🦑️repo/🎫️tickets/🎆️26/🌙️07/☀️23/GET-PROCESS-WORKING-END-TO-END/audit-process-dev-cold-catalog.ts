/** 🥾 Reads the Process3D boot closure before a generated catalog is available. */
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [workspace, variant] = process.argv.slice(2);
if (!workspace || !variant) throw new Error("Provide the workspace and playground variant");
if (process.env.SEMIO_PLUGIN_CATALOG) throw new Error("The cold catalog check requires an empty catalog environment");
const root = resolve(workspace);
const framework = join(root, "🧰️framework/🛍️products");
const registry = join(framework, "💻️os/🔨️modules/🔌️plugin/📇️registry");
const load = (owner: string) => import(pathToFileURL(owner).href);
const [{ generatePluginRegistryReport }, { projectPlaygroundRegistryV1 }, { runtimeComponentClosure }] = await Promise.all([
  load(join(registry, "🔎️discovery/🟦️.ts")),
  load(join(registry, "🎮️playground/🔎️discovery/🟦️.ts")),
  load(join(framework, "🦑️repo/🔨️modules/📚️library/🕸️dependencies/🧩️runtime/🟨️.mjs")),
]);
const [{ specificCatalogPublicationV1 }, { publicationIncludesPackageV1 }, { discoverCatalogPackages }, { registryCatalogInputView, loadCatalogTaxonomy }] = await Promise.all([
  load(join(root, "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts")),
  load(join(registry, "📣️publication/🟦️.ts")),
  load(join(framework, "🦑️repo/🔨️modules/📚️library/🔍️discovery/🧲️registry-catalog-projection/🟦️.ts")),
  load(join(framework, "🦑️repo/🔨️modules/📚️library/🔍️discovery/🔐️taxonomy-authority/🟦️.ts")),
]);
const publication = specificCatalogPublicationV1((path: string) => readFileSync(join(root, path), "utf8"));
const taxonomy = loadCatalogTaxonomy();
const view = registryCatalogInputView(root, taxonomy);
const packages = discoverCatalogPackages(root, taxonomy, view)
  .filter((pkg: { manifestPath: string }) => publicationIncludesPackageV1(publication, pkg.manifestPath));
const { entries, diagnostics } = generatePluginRegistryReport(root, { packages, view, staleChannel: "exclude" });
const matches = projectPlaygroundRegistryV1(root, entries, view).filter((row: { variant: string }) => row.variant === variant);
if (matches.length !== 1) throw new Error(`Expected one declared variant ${variant}, found ${matches.length}`);
const row = matches[0];
const selected = new Set(runtimeComponentClosure(entries, [{ id: row.pluginId, appScoped: true }]));
const owners = entries.filter((entry: { pluginId: string }) => selected.has(entry.pluginId))
  .map(({ pluginId, cratePath }: { pluginId: string; cratePath: string }) => ({ pluginId, cratePath }));
console.log(JSON.stringify({ variant, admitted: entries.length, withheld: diagnostics.map(({ pluginId, code }: { pluginId: string; code: string }) => ({ pluginId, code })), owners, engines: row.engines, devContribution: row.devContribution }));
