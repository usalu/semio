/** 📥️ Node-only loader of the on-disk catalog for command-line tools and tests: the manifest, one document per asset folder
 * (`<category folder>/<asset id>/🔣️.json`), the print profile document and the environment document.
 *
 * @see ../🟦️.ts — `validateAsset`, `validateManifest`
 * @see ../../../🗂️catalog/🔣️.json — the manifest
 */
import { access, readFile, readdir, rename, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { STYLE_IDS } from "../../../🧬️schema/🟦️.ts";
import type { Asset, AssetDocument, EnvironmentDocument, Manifest, PrintProfileDocument, Slug, StyleId } from "../../../🧬️schema/🟦️.ts";
import type { RenditionDocument, Style, StyleDocument } from "../../../🧬️schema/🎭️style/🟦️.ts";
import { STYLES_FOLDER } from "../🎭️styles/🟦️.ts";

/** 🗂️ One asset as read from disk with the folder it came from. */
export type LoadedAsset = { readonly asset: Asset; readonly document: AssetDocument; readonly folder: string; readonly categoryFolder: string; readonly path: string };

/** 📤️ The catalog as read from disk. */
export type LoadedCatalog = { readonly root: string; readonly manifest: Manifest; readonly documents: readonly AssetDocument[]; readonly assets: readonly Asset[]; readonly loaded: readonly LoadedAsset[]; readonly profiles: PrintProfileDocument | null };

/** 📂️ The default catalog directory, `🗂️catalog` beside the modules. */
export const DEFAULT_CATALOG_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../../../🗂️catalog");

/** 🖨️ The folder name of the print profile document under the catalog root. */
export const PRINT_PROFILES_FOLDER = "🖨️print-profiles";

/** 🌤️ The folder name of the environment document under the catalog root. */
export const ENVIRONMENTS_FOLDER = "🌤️environments";

/** ⚛️ Writes a JSON document so a concurrent reader sees the old or the new file, never half of it: the text goes to a temporary file in the same folder, which is then renamed over `path`. */
export async function writeJsonAtomic(path: string, value: unknown): Promise<void> {
  const temporary = `${path}.${process.pid}.tmp`;
  await writeFile(temporary, `${JSON.stringify(value, null, 2)}
`, "utf8");
  await rename(temporary, path);
}

async function readJson<T>(path: string, signal?: AbortSignal): Promise<T> {
  signal?.throwIfAborted();
  return JSON.parse(await readFile(path, "utf8")) as T;
}

async function readOptional<T>(path: string, signal?: AbortSignal): Promise<T | null> {
  try {
    return await readJson<T>(path, signal);
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
    throw error;
  }
}

/** 📁️ Reads the print profile document of a catalog root, `null` when it does not exist. */
export function loadPrintProfiles(root: string = DEFAULT_CATALOG_ROOT, signal?: AbortSignal): Promise<PrintProfileDocument | null> {
  return readOptional<PrintProfileDocument>(resolve(root, PRINT_PROFILES_FOLDER, "🔣️.json"), signal);
}

/** 📦️ Reads the environment preset document of a catalog root, `null` when it does not exist. */
export function loadEnvironments(root: string = DEFAULT_CATALOG_ROOT, signal?: AbortSignal): Promise<EnvironmentDocument | null> {
  return readOptional<EnvironmentDocument>(resolve(root, ENVIRONMENTS_FOLDER, "🔣️.json"), signal);
}

/** 📥️ Reads `🔣️.json` of the catalog root, every asset document of every category folder it lists (asset folders without a document are skipped, so a partly authored archive still loads) and the print profiles. Assets come in folder order within manifest category order. `only` names the asset folders to read; every other asset is skipped without being parsed (a cast export reads the dozens of assets it draws, not the whole archive). */
export async function loadCatalogFromFiles(root: string = DEFAULT_CATALOG_ROOT, signal?: AbortSignal, only?: ReadonlySet<string>): Promise<LoadedCatalog> {
  const manifest = await readJson<Manifest>(resolve(root, "🔣️.json"), signal);
  const loaded: LoadedAsset[] = [];
  for (const category of manifest.categories) {
    let folders: string[];
    try {
      folders = (await readdir(resolve(root, category.folder), { withFileTypes: true })).filter((entry) => entry.isDirectory()).map((entry) => entry.name).sort();
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") continue;
      throw error;
    }
    for (const folder of folders) {
      if (only !== undefined && !only.has(folder)) continue;
      const path = resolve(root, category.folder, folder, "🔣️.json");
      const document = await readOptional<AssetDocument>(path, signal);
      if (document !== null) loaded.push({ asset: document.asset, document, folder: folder as Slug, categoryFolder: category.folder, path });
    }
  }
  return { root, manifest, documents: loaded.map((entry) => entry.document), assets: loaded.map((entry) => entry.asset), loaded, profiles: await loadPrintProfiles(root, signal) };
}

/** 🌊️ One asset streamed from disk with the exact text of its document (for digests). */
export type StreamedAsset = LoadedAsset & { readonly text: string };

/** 📖️ The asset documents of a catalog root in the order of {@link loadCatalogFromFiles}, as `{ categoryFolder, folder, path }`, without reading them. */
export async function assetPathsFromFiles(root: string = DEFAULT_CATALOG_ROOT, signal?: AbortSignal): Promise<readonly { readonly categoryFolder: string; readonly folder: Slug; readonly path: string }[]> {
  const manifest = await readJson<Manifest>(resolve(root, "🔣️.json"), signal);
  const out: { categoryFolder: string; folder: Slug; path: string }[] = [];
  for (const category of manifest.categories) {
    let folders: string[];
    try {
      folders = (await readdir(resolve(root, category.folder), { withFileTypes: true })).filter((entry) => entry.isDirectory()).map((entry) => entry.name).sort();
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") continue;
      throw error;
    }
    for (const folder of folders) {
      const path = resolve(root, category.folder, folder, "🔣️.json");
      try {
        await access(path);
      } catch {
        continue;
      }
      out.push({ categoryFolder: category.folder, folder: folder as Slug, path });
    }
  }
  return out;
}

/** 🚨️ Reads one asset of {@link assetPathsFromFiles} with its text; throws when the folder does not carry the asset id. */
export async function readStreamedAsset(entry: { readonly categoryFolder: string; readonly folder: Slug; readonly path: string }, signal?: AbortSignal): Promise<StreamedAsset> {
  signal?.throwIfAborted();
  const text = await readFile(entry.path, "utf8");
  const document = JSON.parse(text) as AssetDocument;
  if (document.asset.id !== entry.folder) throw new Error(`asset ${document.asset.id} lives in the folder ${entry.folder}, the folder must carry the asset id`);
  return { asset: document.asset, document, folder: entry.folder, categoryFolder: entry.categoryFolder, path: entry.path, text };
}

/** 🌊️ Every asset of {@link assetPathsFromFiles}, one at a time and in the same order: the previous document is garbage by the time the next one is parsed, so a pass over the whole catalog (774 MB of JSON, 23 MB for the largest asset) holds one asset instead of all of them. */
export async function* streamAssetsFromFiles(root: string = DEFAULT_CATALOG_ROOT, signal?: AbortSignal): AsyncGenerator<StreamedAsset, void, undefined> {
  for (const entry of await assetPathsFromFiles(root, signal)) yield await readStreamedAsset(entry, signal);
}

/** 🎭️ One style of the registry as read from disk with the folder it came from. */
export type LoadedStyle = { readonly style: Style; readonly document: StyleDocument; readonly folder: string; readonly path: string };

/** 📚️ Reads the style registry `<root>/🎭️styles/<style>/🔣️.json`, one document per style folder in the order of the style ids (realistic first); folders that are no style id are skipped, a missing registry is empty. */
export async function loadStyles(root: string = DEFAULT_CATALOG_ROOT, signal?: AbortSignal): Promise<readonly LoadedStyle[]> {
  let folders: string[];
  try {
    folders = (await readdir(resolve(root, STYLES_FOLDER), { withFileTypes: true })).filter((entry) => entry.isDirectory()).map((entry) => entry.name);
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return [];
    throw error;
  }
  const loaded: LoadedStyle[] = [];
  for (const folder of [...folders].sort((a, b) => STYLE_IDS.indexOf(a as StyleId) - STYLE_IDS.indexOf(b as StyleId))) {
    const path = resolve(root, STYLES_FOLDER, folder, "🔣️.json");
    const document = await readOptional<StyleDocument>(path, signal);
    if (document !== null) loaded.push({ style: document.style, document, folder, path });
  }
  return loaded;
}

/** 🖼️ The rendition of an asset in a style: `<root>/<category folder>/<asset>/🎭️styles/<style>/🔣️.json`, `null` when the asset has none in that style (realistic is the asset itself and has no rendition file). */
export function readRendition(categoryFolder: string, slug: Slug, style: StyleId, root: string = DEFAULT_CATALOG_ROOT, signal?: AbortSignal): Promise<RenditionDocument | null> {
  return readOptional<RenditionDocument>(resolve(root, categoryFolder, slug, STYLES_FOLDER, style, "🔣️.json"), signal);
}

/** 🎨️ The styles an asset is offered in, in the order of the style ids: realistic and every style whose rendition file exists in the asset folder. */
export async function availableStyles(categoryFolder: string, slug: Slug, root: string = DEFAULT_CATALOG_ROOT, signal?: AbortSignal): Promise<readonly StyleId[]> {
  const found: StyleId[] = ["realistic"];
  for (const style of STYLE_IDS.slice(1)) {
    signal?.throwIfAborted();
    try {
      await access(resolve(root, categoryFolder, slug, STYLES_FOLDER, style, "🔣️.json"));
      found.push(style);
    } catch {
      continue;
    }
  }
  return found;
}

/** 🗺️ The styles of every asset folder of the catalog (`available` of the manifest check): asset id to its styles, realistic included, for every asset folder of every category of the manifest. */
export async function availableStylesByAsset(root: string = DEFAULT_CATALOG_ROOT, signal?: AbortSignal): Promise<ReadonlyMap<Slug, readonly StyleId[]>> {
  const out = new Map<Slug, readonly StyleId[]>();
  for (const entry of await assetPathsFromFiles(root, signal)) out.set(entry.folder, await availableStyles(entry.categoryFolder, entry.folder, root, signal));
  return out;
}
