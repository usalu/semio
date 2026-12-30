import { compileJsonSchemaSubset } from "../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };

export const NORMS_MODULES_ROUTE = "🔌️plugin-modules";
export const NORMS_SITE_CATALOG_PATH = NORMS_MODULES_ROUTE + "/🧾️catalog.json";
export type NormsSiteCatalogV1 = Readonly<{ version: 1; modules: readonly Readonly<{ pluginId: string; files: readonly Readonly<{ path: string; bytes: number }>[] }>[] }>;
let catalogContract: ReturnType<typeof compileJsonSchemaSubset> | undefined;

/** 🧾️ Admits one portable core roster with a distinct directory per component. */
export function parseNormsSiteCatalogV1(value: unknown): NormsSiteCatalogV1 {
  const invalid = () => Error("Invalid Norms site catalog");
  catalogContract ??= compileJsonSchemaSubset(schema.definitions.Catalog);
  if (catalogContract.validate(value).length) throw invalid();
  const catalog = value as NormsSiteCatalogV1, plugins = new Set<string>(), directories = new Set<string>();
  for (const module of catalog.modules) {
    const directory = module.files[0]!.path.split("/")[0]!, key = directory.normalize("NFC").toLowerCase();
    const files = new Set<string>();
    if (plugins.has(module.pluginId) || directories.has(key)) throw invalid();
    plugins.add(module.pluginId);
    directories.add(key);
    for (const file of module.files) {
      const path = file.path.normalize("NFC").toLowerCase();
      if (files.has(path) || file.path.split("/")[0] !== directory || file.bytes >= schema.definitions.Policy.const.fileLimitBytes) throw invalid();
      files.add(path);
    }
  }
  return catalog;
}
