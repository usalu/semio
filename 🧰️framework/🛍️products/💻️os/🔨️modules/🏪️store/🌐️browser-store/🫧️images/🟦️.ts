import { BYTE_READ_WINDOW } from "../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { storedChildren, type StoredLink } from "../../../../../../🔨️modules/📡️replication/🎮️mutation/🔗️stored-link/🟦️.ts";
import { referenceLineLinks } from "../../👷️worker/🫧️blob-transfer/🟦️.ts";
import type { BrowserBlobStore } from "../../👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { browserBlobHolderV1 } from "../📚️library/🟦️.ts";

export type BrowserArchiveBlobSourceV1 = Readonly<{ holder: string; hashes: ReadonlySet<string> }>;

/** 🖼️ Pins whole trees under the document before writing its archive. A restored archive must name the exact verified
 * roster and every blob must still be held by the restore. Older saves and undo keep their bytes until purge.
 * @see ../../👷️worker/🧱️blob-cache/🗄️store/🟦️.ts */
export async function keepBrowserImagesV1(
  blobs: Pick<BrowserBlobStore, "get" | "pin" | "hold">,
  documentId: string,
  lines: readonly string[],
  signal?: AbortSignal,
  announce: (hashes: readonly string[]) => void = () => {},
  source?: BrowserArchiveBlobSourceV1,
): Promise<readonly string[]> {
  const pending: StoredLink[] = referenceLineLinks([...lines]);
  const found = new Map<string, Awaited<ReturnType<BrowserBlobStore["get"]>>>();
  while (pending.length) {
    signal?.throwIfAborted();
    const link = pending.pop()!;
    if (found.has(link.hash)) continue;
    const blob = await blobs.get(link.hash);
    if (blob === undefined) throw new Error(`browser image blob ${link.hash} is not on this device`);
    const children = storedChildren(link, blob.bytes);
    if (children === null) throw new Error(`browser image blob ${link.hash} is damaged`);
    found.set(link.hash, source === undefined ? blob : undefined);
    pending.push(...children);
  }
  signal?.throwIfAborted();
  const kept = [...found.keys()].sort();
  if (source !== undefined && (kept.length !== source.hashes.size || kept.some(hash => !source.hashes.has(hash)))) {
    throw new Error("browser-archive.source-roster");
  }
  announce(kept);
  const holder = browserBlobHolderV1(documentId);
  const options = signal === undefined ? {} : { signal };
  if (source === undefined) {
    for (const hash of kept) await blobs.pin(holder, [found.get(hash)!], options);
  } else {
    for (let at = 0; at < kept.length; at += BYTE_READ_WINDOW) {
      signal?.throwIfAborted();
      const missing = await blobs.hold(holder, kept.slice(at, at + BYTE_READ_WINDOW), { ...options, sourceHolder: source.holder });
      if (missing.length) throw new Error("browser-archive.source-custody");
    }
  }
  signal?.throwIfAborted();
  return kept;
}
