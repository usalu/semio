import { stagePortableArchiveBlobV1, type PortableArchiveControlV1 } from "../../../../../../📡️spr/🧵️channel/📦️archive/📦️portable/🌐️browser/🟦️.ts";
import { BYTE_CONTENT_TREE } from "../../../../../../🏪️store/📦️blob/🌳️closure/🧱️bytes/🟦️.ts";
import { fetchWantedBlobBytes } from "../../../../../../🏪️store/👷️worker/🫧️blob-transfer/🙋️want/🟦️.ts";
import { DOCUMENT_ARCHIVE_MEDIA_TYPE } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { archiveByteFileRootsV1, archiveByteFileStoreV1 } from "../🫧️byte-files/🟦️.ts";

/** 📤️ Stages a download with the exact canonical document and all authorized byte-file content. */
export function stageShellPortableArchiveV1(archive: Uint8Array | Blob, references: Parameters<typeof archiveByteFileRootsV1>[0], control: PortableArchiveControlV1): Promise<Blob> {
  const roots = archiveByteFileRootsV1(references);
  return stagePortableArchiveBlobV1(archive, roots, BYTE_CONTENT_TREE, async ({ hash }, signal) => {
    const store = archiveByteFileStoreV1();
    const local = async () => (await store.get(hash))?.bytes;
    return (await local()) ?? fetchWantedBlobBytes(hash, local, signal);
  }, control, DOCUMENT_ARCHIVE_MEDIA_TYPE);
}
