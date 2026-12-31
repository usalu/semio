import { readStoredZipRanges } from "../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/🟦️.ts";
import { hasGlbRangeFraming } from "../../../../../../../../🔨️modules/🧊️3d/🗿️model/glb-framing.ts";

import { parseByteFileUrl } from "../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { readBlobBytesBoundedV1 } from "../🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";

export const PORTABLE_CATALOG_NAME = /\.puzzle-catalog\.zip$/iu;
const maximumCatalogBytes = 3 * 1024 * 1024;
const maximumManifestBytes = 256 * 1024;
const maximumRepresentations = 32;
const invalid = () => new Error("portable-catalog.invalid");
const object = (value: unknown) =>
  typeof value === "object" && value !== null && !Array.isArray(value) ? value as Record<string, unknown> : undefined;

/** 🧷️ The selected catalog does not bind its archived meshes to the authored representations. */
export class PortableCatalogBindingRefusal extends Error {
  constructor() { super("portable-catalog.invalid-bindings"); }
}

type CatalogControl = Readonly<{
  signal: AbortSignal;
  progress: (completed: number, total: number) => void;
}>;
type Staging = CatalogControl & Readonly<{
  keep: (file: Blob, control: CatalogControl) => Promise<string>;
}>;

function attachedOrdinals(value: unknown, schema: string): number[] {
  const manifest = object(value);
  if (!manifest || manifest.schema !== schema) throw invalid();
  const three = schema === "manifest";
  const five = schema === "block5d.catalog.geometry.v2";
  if (!three && !five) throw invalid();
  const kinds = manifest.objectKinds;
  const rows = three
    ? Array.isArray(kinds) && kinds.length === 1 ? object(kinds[0])?.representations : undefined
    : manifest.representations;
  if (!Array.isArray(rows) || rows.length > maximumRepresentations) throw new PortableCatalogBindingRefusal();

  const ordinals: number[] = [];
  for (const [ordinal, row] of rows.entries()) {
    const url = object(row)?.url;
    if (five && url === null) continue;
    if (typeof url !== "string" || /^semio-blob:/i.test(url)) throw new PortableCatalogBindingRefusal();
    if (!/^semio-catalog:/i.test(url)) continue;
    if (url !== "semio-catalog:meshes/" + ordinal + ".glb") throw new PortableCatalogBindingRefusal();
    ordinals.push(ordinal);
  }
  return ordinals;
}

/** 📥️ Validates the stored ZIP and stages exactly its GLBs before issuing any guest invocation. */
export async function pickPortableCatalogV1(file: File, schema: string, staging: Staging) {
  const { signal, progress, keep } = staging;
  signal.throwIfAborted();
  if (!PORTABLE_CATALOG_NAME.test(file.name) || file.size > maximumCatalogBytes) throw invalid();
  const read = (from: number, to: number) => readBlobBytesBoundedV1(file.slice(from, to), {
    signal, maximumBytes: to - from, chunkBytes: 64 * 1024, progress: () => {},
  });
  const [manifest, ...attachments] = await readStoredZipRanges(file.size, maximumRepresentations + 1, read, {
    signal, progress: verified => progress(verified, file.size * 2),
  });
  if (manifest?.name !== "catalog.json" || manifest.length > maximumManifestBytes || attachments.length === 0) throw invalid();
  const contents = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(await read(manifest.start, manifest.start + manifest.length));
  const ordinals = attachedOrdinals(JSON.parse(contents), schema);
  if (ordinals.length !== attachments.length) throw new PortableCatalogBindingRefusal();
  let total = 0;
  for (const [index, { name, start, length }] of attachments.entries()) {
    if (name !== "meshes/" + ordinals[index] + ".glb") throw new PortableCatalogBindingRefusal();
    if (!(await hasGlbRangeFraming(length, (from, to) => read(start + from, start + to)))) throw invalid();
    total += length;
  }
  const assets: Record<string, string> = {};
  let offset = file.size;
  progress(offset, file.size + total);
  for (const [index, { start, length }] of attachments.entries()) {
    signal.throwIfAborted();
    const url = await keep(file.slice(start, start + length), {
      signal,
      progress: completed => progress(offset + completed, file.size + total),
    });
    if (parseByteFileUrl(url)?.byteSize !== length) throw invalid();
    assets[String(ordinals[index])] = url;
    offset += length;
    progress(offset, file.size + total);
  }
  signal.throwIfAborted();
  return { name: file.name, contents, args: { fileCatalog: schema, fileCatalogAssets: JSON.stringify(assets) }, references: Object.values(assets) };
}
