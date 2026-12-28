import {decodeDocumentArchiveBytes} from "@semio-tech/framework/wire-contracts";
import {receiveMediaExportBytes} from "../../../../🎬️media/🚚️lifecycle/🟦️.ts";
import type {PluginWasmHandle} from "../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import {THUMBNAIL_POLICY_V1, type PictureOutputV1} from "../🟦️.ts";

type ExportHandle = Pick<PluginWasmHandle, "createApp" | "destroyApp" | "loadAppDocumentArchive" | "readAppDocumentIdentity" | "submitMediaExport" | "pollMediaExport" | "cancelMediaExport" | "takeMediaExportChunk">;
type SavedPictureRequestV1 = Readonly<{handle: ExportHandle; appId: string; instanceId: number; picture: PictureOutputV1; saved: Uint8Array; signal: AbortSignal}>;

/** 🧊️ Replays the saved archive into a detached instance before requesting its picture. */
export async function savedPictureV1({handle, appId, instanceId, picture, saved, signal}: SavedPictureRequestV1): Promise<Uint8Array | null> {
  const load = handle.loadAppDocumentArchive;
  if (signal.aborted || load === undefined) return null;
  const original = await handle.readAppDocumentIdentity(instanceId);
  if (signal.aborted) return null;
  if (original.app_instance_id !== instanceId || original.parent_document_id === null) throw new Error("thumbnail.document-owner");
  const archive = decodeDocumentArchiveBytes(saved);
  const detached = await handle.createApp(appId);
  if (detached === instanceId) throw new Error("thumbnail.document-owner");
  try {
    if (signal.aborted) return null;
    await load.call(handle, detached, archive, signal);
    if (signal.aborted) return null;
    const identity = await handle.readAppDocumentIdentity(detached);
    if (identity.app_instance_id !== detached || identity.parent_document_id !== original.parent_document_id) throw new Error("thumbnail.document-owner");
    let result: Uint8Array | null = null, tooLarge = false;
    const completed = await receiveMediaExportBytes({
      instanceId: detached, parentDocumentId: identity.parent_document_id, revision: identity.base_revision,
      outputPort: picture.port, mediaType: picture.mediaType, port: handle,
      cancelled: () => signal.aborted || tooLarge,
      progress: () => {},
    }, {
      begin: (_, total) => { tooLarge = total > THUMBNAIL_POLICY_V1.maximumSourceBytes; },
      page: (chunk, completed, total) => {
        result ??= new Uint8Array(total);
        result.set(chunk, completed - chunk.length);
      },
    });
    return completed && !signal.aborted ? result : null;
  } finally {
    await handle.destroyApp(detached);
  }
}
