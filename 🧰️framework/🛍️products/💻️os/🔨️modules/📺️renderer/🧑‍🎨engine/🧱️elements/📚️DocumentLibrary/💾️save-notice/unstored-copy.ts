import { archiveByteFileRootsV1 } from "../../🏛️ShellHost/📤️document-transfer-tabs/🫧️byte-files/🟦️.ts";
import { visitByteFileBlobs } from "../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { unwrapBlob } from "../../../../../../../../🔨️modules/🔲️pixels/🧱️tiles/🟦️.ts";
import type { BrowserBlobsV1 } from "../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";

/** 🫧️ Holds and verifies the exact bounded byte-file closure of an inspected archive. */
export async function visitUnstoredCopyFilesV1(references: readonly Parameters<typeof visitByteFileBlobs>[0][], blobs: Pick<BrowserBlobsV1, "get">, hold: (hash: string) => Promise<void>, signal: AbortSignal, current: () => void, progress: (completed: number, total: number) => void = () => {}): Promise<void> {
  archiveByteFileRootsV1(references);
  const unique = [...new Map(references.map(reference => [reference.root, reference])).values()];
  const total = unique.reduce((sum, reference) => sum + reference.byteSize, 0);
  let completed = 0;
  for (const reference of unique) await visitByteFileBlobs(reference, async hash => {
    current();
    await hold(hash);
    const blob = await blobs.get(hash);
    current();
    if (!blob) return undefined;
    if (blob.encoding !== "raw" && blob.encoding !== "deflate") throw new Error("browser-document.blob-encoding");
    return unwrapBlob(blob.encoding, blob.bytes, hash);
  }, (link, bytes) => { if (link.kind === "chunk") progress(completed += bytes.length, total); }, signal);
  current();
}
