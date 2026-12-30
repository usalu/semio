import { BYTE_READ_WINDOW } from "../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { storedChildren, type StoredLink } from "../../../../../../🔨️modules/📡️replication/🎮️mutation/🔗️stored-link/🟦️.ts";
import { referenceLineLinks } from "../../👷️worker/🫧️blob-transfer/🟦️.ts";
import { BlobStoreFault, type BrowserBlobStore } from "../../👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { browserCustodyHolderV1, requireBrowserCustodyV1, requireCompleteBrowserAcknowledgementV1 } from "../🔒️custody/🟦️.ts";
import type { BrowserCustodyAuthorityV1 } from "../🟦️.ts";

export type BrowserArchiveBlobSourceV1 = Readonly<{ holder: string; hashes: ReadonlySet<string> }>;

/** 🖼️ Pins whole trees under the document before writing its archive. A restored archive must name the exact verified
 * roster and every blob must still be held by the restore. Older saves and undo keep their bytes until purge.
 * @see ../../👷️worker/🧱️blob-cache/🗄️store/🟦️.ts */
async function keepBrowserImagesOwnedV1(
  blobs: Pick<BrowserBlobStore, "get" | "pin" | "hold">,
  documentId: string,
  lines: readonly string[],
  signal?: AbortSignal,
  announce: (hashes: readonly string[]) => void = () => {},
  source?: BrowserArchiveBlobSourceV1,
  /** 🕳️ Given where a write must not wait on a file: a listed one this device does not hold is told here and stays named. */
  missing?: (hash: string) => void,
  custody?: BrowserCustodyAuthorityV1,
  temporaryHolder?: string,
): Promise<readonly string[]> {
  if (temporaryHolder === undefined) { if (!custody) throw new Error("browser-custody.original-required"); requireBrowserCustodyV1(custody.permit, documentId); }
  const pending: StoredLink[] = referenceLineLinks([...lines]);
  const found = new Map<string, Awaited<ReturnType<BrowserBlobStore["get"]>>>();
  const absent = new Set<string>();
  while (pending.length) {
    signal?.throwIfAborted();
    const link = pending.pop()!;
    if (found.has(link.hash) || absent.has(link.hash)) continue;
    let blob: Awaited<ReturnType<BrowserBlobStore["get"]>>;
    try { blob = await blobs.get(link.hash); } catch (error) {
      signal?.throwIfAborted();
      if (missing === undefined || source !== undefined || !(error instanceof BlobStoreFault) || error.code !== "blob.hash-mismatch" || error.hash !== link.hash) throw error;
      absent.add(link.hash);
      missing(link.hash);
      continue;
    }
    const children = blob === undefined ? null : storedChildren(link, blob.bytes);
    if (blob === undefined || children === null) {
      if (missing === undefined || source !== undefined) throw new Error(blob === undefined ? `browser image blob ${link.hash} is not on this device` : `browser image blob ${link.hash} is damaged`);
      absent.add(link.hash);
      missing(link.hash);
      continue;
    }
    found.set(link.hash, source === undefined ? blob : undefined);
    pending.push(...children);
  }
  signal?.throwIfAborted();
  const kept = [...found.keys()].sort();
  if (source !== undefined && (kept.length !== source.hashes.size || kept.some(hash => !source.hashes.has(hash)))) {
    throw new Error("browser-archive.source-roster");
  }
  if (custody) requireBrowserCustodyV1(custody.permit, documentId);
  const holder = temporaryHolder ?? browserCustodyHolderV1(documentId, custody!.generation);
  const options = signal === undefined ? {} : { signal };
  if (source === undefined) {
    for (const hash of kept) { if (custody) requireBrowserCustodyV1(custody.permit, documentId); await blobs.pin(holder, [found.get(hash)!], options); }
  } else {
    for (let at = 0; at < kept.length; at += BYTE_READ_WINDOW) {
      signal?.throwIfAborted();
      if (custody) requireBrowserCustodyV1(custody.permit, documentId);
      const missing = await blobs.hold(holder, kept.slice(at, at + BYTE_READ_WINDOW), { ...options, sourceHolder: source.holder });
      if (missing.length) throw new Error("browser-archive.source-custody");
    }
  }
  signal?.throwIfAborted();
  if (custody) requireBrowserCustodyV1(custody.permit, documentId);
  announce(kept);
  return temporaryHolder !== undefined || absent.size === 0 ? kept : [...kept, ...absent].sort();
}

export function keepBrowserImagesV1(blobs: Pick<BrowserBlobStore, "get" | "pin" | "hold">, documentId: string, lines: readonly string[], signal: AbortSignal | undefined, announce: ((hashes: readonly string[]) => void) | undefined, source: BrowserArchiveBlobSourceV1 | undefined, missing: ((hash: string) => void) | undefined, custody: BrowserCustodyAuthorityV1): Promise<readonly string[]> {
 return keepBrowserImagesOwnedV1(blobs, documentId, lines, signal, announce, source, missing, custody);
}

export async function withTemporaryBrowserImagesV1<T>(blobs: Pick<BrowserBlobStore, "get" | "pin" | "hold" | "acknowledge">, lines: readonly string[], signal: AbortSignal | undefined, run: (hashes: readonly string[]) => Promise<T>, missing?: (hash: string) => void): Promise<T> {
 if(lines.length===0){signal?.throwIfAborted();return run([]);}
 const holder = "browser-file:" + crypto.randomUUID();
 let failed = false;
 try {
  const hashes = await keepBrowserImagesOwnedV1(blobs, "", lines, signal, undefined, undefined, missing, undefined, holder);
  signal?.throwIfAborted();
  return await run(hashes);
 } catch (error) {
  failed = true;
  throw error;
 } finally {
  try { requireCompleteBrowserAcknowledgementV1(await blobs.acknowledge(holder)); } catch (error) { if (!failed) throw error; console.warn("[browser-file] temporary image cleanup failed", error); }
 }
}
