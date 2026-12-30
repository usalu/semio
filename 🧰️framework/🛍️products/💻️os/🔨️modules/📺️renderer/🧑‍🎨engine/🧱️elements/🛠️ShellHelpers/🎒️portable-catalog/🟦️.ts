import { readStoredZip } from "../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/🟦️.ts";
import { hasGlbFraming } from "../../../../../../../../🔨️modules/🧊️3d/🗿️model/glb-framing.ts";

export const PORTABLE_CATALOG_NAME = /\.puzzle-catalog\.zip$/iu;
const maximumCatalogBytes = 3 * 1024 * 1024;
const maximumManifestBytes = 256 * 1024;
const memberName = /^meshes\/(0|[1-9][0-9]?)\.glb$/u;

type CatalogControl = Readonly<{
  signal: AbortSignal;
  progress: (completed: number, total: number) => void;
}>;
type Staging = CatalogControl & Readonly<{
  keep: (file: Blob, control: CatalogControl) => Promise<string>;
}>;

/** 📥️ Validates the stored ZIP and stages exactly its GLBs before issuing any guest invocation. */
export async function pickPortableCatalogV1(file: File, schema: string, staging: Staging) {
  const { signal, progress, keep } = staging;
  const invalid = () => new Error("portable-catalog.invalid");
  signal.throwIfAborted();
  if (!PORTABLE_CATALOG_NAME.test(file.name) || file.size > maximumCatalogBytes) throw invalid();
  const bytes = new Uint8Array(await file.arrayBuffer());
  signal.throwIfAborted();
  const [manifest, ...attachments] = readStoredZip(bytes, 33);
  if (manifest?.name !== "catalog.json" || manifest.bytes.length > maximumManifestBytes || attachments.length === 0) throw invalid();
  const contents = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(manifest.bytes);
  const tags = JSON.parse(contents);
  if (typeof tags !== "object" || tags === null || tags.schema !== schema) throw invalid();
  let previous = -1;
  let total = 0;
  const members = attachments.map(entry => {
    const key = memberName.exec(entry.name)?.[1];
    if (key === undefined) throw invalid();
    const ordinal = Number(key);
    if (ordinal <= previous || ordinal >= 32 || !hasGlbFraming(entry.bytes)) throw invalid();
    previous = ordinal;
    total += entry.bytes.length;
    return { key, start: entry.bytes.byteOffset, length: entry.bytes.length };
  });
  const assets: Record<string, string> = {};
  let offset = 0;
  for (const { key, start, length } of members) {
    signal.throwIfAborted();
    assets[key] = await keep(file.slice(start, start + length), {
      signal,
      progress: completed => progress(offset + completed, total),
    });
    offset += length;
  }
  signal.throwIfAborted();
  return { name: file.name, contents, args: { fileCatalog: schema, fileCatalogAssets: JSON.stringify(assets) }, references: Object.values(assets) };
}
