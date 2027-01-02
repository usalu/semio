import { decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { inspectPortableArchiveV1, byteReferenceLinesV1 } from "../../../../../🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/📦️archive-byte-references/🟦️.ts";

/** 📦️ Reopens the exact encoded archive and returns its verified recursive byte references. */
export async function inspectWgpuPortableArchiveV1(handle: Parameters<typeof inspectPortableArchiveV1>[0], app: Parameters<typeof inspectPortableArchiveV1>[1], bytes: Uint8Array, signal: AbortSignal, progress?: (completed: number, total: number | null) => void): Promise<readonly string[]> {
  signal.throwIfAborted();
  return byteReferenceLinesV1(await inspectPortableArchiveV1(handle, app, decodeDocumentArchiveBytes(bytes), { signal, progress }));
}
