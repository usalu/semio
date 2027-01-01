import catalogPolicy from "../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/📚️bundle/🎒️catalog/🔣️.json";
import { Blake3Hasher } from "@semio-tech/framework-hash";
import { readStoredZipRanges } from "../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/🟦️.ts";
import { createGlbStreamFraming } from "../../../../../../../../🔨️modules/🧊️3d/🗿️model/glb-framing.ts";

import { parseByteFileUrl } from "../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import type { ByteFileContentClaimV1 } from "../🗂️byte-file-import/🟦️.ts";
import { FileOpenSizeRefusalV1, readBlobBytesBoundedV1 } from "../🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";

export const PORTABLE_CATALOG_NAME = /\.puzzle-catalog\.zip$/iu;
const { streamedArchiveBytes, meshBytes, manifest3dBytes, manifest5dBytes, meshCount } = catalogPolicy.const;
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
  keepVerified: (file: Blob, claim: ByteFileContentClaimV1, control: CatalogControl) => Promise<string>;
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
  if (!Array.isArray(rows) || rows.length > meshCount) throw new PortableCatalogBindingRefusal();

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
  const { signal, progress, keepVerified } = staging;
  signal.throwIfAborted();
  if (!PORTABLE_CATALOG_NAME.test(file.name)) throw invalid();
  if (file.size > streamedArchiveBytes) throw new FileOpenSizeRefusalV1(file.name, file.size, streamedArchiveBytes);
  const maximumManifestBytes = schema === "manifest" ? manifest3dBytes : schema === "block5d.catalog.geometry.v2" ? manifest5dBytes : null;
  if (maximumManifestBytes === null) throw invalid();
  const read = (from: number, to: number) => readBlobBytesBoundedV1(file.slice(from, to), {
    signal, maximumBytes: to - from, chunkBytes: 64 * 1024, progress: () => {},
  });
  let contents = "";
  let ordinals: number[] = [];
  const claims: ByteFileContentClaimV1[] = [];
  const [manifest, ...attachments] = await readStoredZipRanges(file.size, meshCount + 1, read, {
    signal, progress: verified => progress(verified, file.size * 2),
    inspect: ({ name, length }, index, directory) => {
      if (index === 0) {
        if (name !== "catalog.json" || length > maximumManifestBytes || directory.length < 2) throw invalid();
        const bytes = new Uint8Array(length);
        let offset = 0;
        return {
          append(part) {
            bytes.set(part, offset);
            offset += part.length;
          },
          verified() {
            contents = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes);
            ordinals = attachedOrdinals(JSON.parse(contents), schema);
            if (ordinals.length + 1 !== directory.length || ordinals.some((ordinal, position) => directory[position + 1]?.name !== "meshes/" + ordinal + ".glb")) {
              throw new PortableCatalogBindingRefusal();
            }
          },
        };
      }
      if (length > meshBytes) throw new FileOpenSizeRefusalV1(file.name, length, meshBytes);
      const hash = new Blake3Hasher(), frame = createGlbStreamFraming(length);
      return {
        append(part) {
          hash.update(part);
          frame.append(part);
        },
        verified() {
          if (!frame.valid()) throw invalid();
          const contentBlake3 = Array.from(hash.digest(), byte => byte.toString(16).padStart(2, "0")).join("");
          claims.push({ byteSize: length, contentBlake3 });
        },
      };
    },
  });
  if (manifest === undefined) throw invalid();
  const total = attachments.reduce((sum, member) => sum + member.length, 0);
  const assets: Record<string, string> = {};
  let offset = file.size;
  progress(offset, file.size + total);
  for (const [index, { start, length }] of attachments.entries()) {
    signal.throwIfAborted();
    const url = await keepVerified(file.slice(start, start + length), claims[index]!, {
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
