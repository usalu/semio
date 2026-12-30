/** 🫙️ Downloads a mesh only the host holds, by the URL the guest names: a `semio-blob:` byte file kept beside the document,
 * read blob by blob from the local store or the shared sources with progress and cancellation, or a mesh the page publishes.
 * @see ../../../📤️document-transfer-tabs/🫧️byte-files/🟦️.ts */
import { MESH_DELIVERY_CATALOG, meshAssetTransportUrl } from "@semio-tech/framework/assets/mesh";
import { publishedPageUrl } from "@semio-tech/framework/assets/published-page";
import { parseByteFileUrl } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { collectPortableArchiveFilesV1 } from "../../../📤️document-transfer-tabs/🫧️byte-files/🟦️.ts";

type ByteFileDownload = Readonly<{
  load: (hash: string) => Promise<Uint8Array | undefined>;
  signal: AbortSignal;
  progress: (completed: number, total: number) => void;
  deliver: (file: Blob) => void;
  request?: (url: string, init: Readonly<{ signal: AbortSignal }>) => Promise<Response>;
}>;

/** 📥️ Delivers the exact bytes `url` names and answers their length; nothing is delivered when a blob is missing or altered. */
export async function deliverByteFileDownloadV1(url: string, mimeType: string, { load, signal, progress, deliver, request = fetch }: ByteFileDownload): Promise<number> {
  if (MESH_DELIVERY_CATALOG.some((entry) => entry.url === url)) {
    signal.throwIfAborted();
    const response = await request(publishedPageUrl(meshAssetTransportUrl(url, MESH_DELIVERY_CATALOG)), { signal });
    if (!response.ok) throw new Error("byte-file-download.page-mesh-unavailable");
    const bytes = new Uint8Array(await response.arrayBuffer());
    signal.throwIfAborted();
    progress(bytes.byteLength, bytes.byteLength);
    deliver(new Blob([bytes], { type: mimeType }));
    return bytes.byteLength;
  }
  const file = parseByteFileUrl(url);
  if (file === null) throw new Error("byte-file-download.invalid-reference");
  signal.throwIfAborted();
  const [collected] = await collectPortableArchiveFilesV1([file], load, { signal, progress });
  signal.throwIfAborted();
  deliver(new Blob([collected!.bytes], { type: mimeType }));
  return file.byteSize;
}
