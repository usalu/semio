import { stagePortableArchiveBlobV1 } from "../../../../../../📡️spr/🧵️channel/📦️archive/📦️portable/🌐️browser/🟦️.ts";
import { BYTE_CONTENT_TREE } from "../../../../../../🏪️store/📦️blob/🌳️closure/🧱️bytes/🟦️.ts";
import { archiveByteFileRootsV1, archiveByteFileStoreV1 } from "../🫧️byte-files/🟦️.ts";

/** 📤️ Stages a portable carrier with every verified blob named by the captured archive. */
export function stageShellPortableArchiveV1(archive: Uint8Array, references: Parameters<typeof archiveByteFileRootsV1>[0], control: { readonly signal: AbortSignal; readonly progress?: (completed: number, total: number | null) => void }) {
  const store = archiveByteFileStoreV1();
  return stagePortableArchiveBlobV1(archive, archiveByteFileRootsV1(references), BYTE_CONTENT_TREE, async (link, signal) => { signal.throwIfAborted(); const blob = await store.get(link.hash); signal.throwIfAborted(); return blob?.bytes; }, control);
}
