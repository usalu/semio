import type {PluginUiRefreshRequest} from "@semio-tech/framework";
import type {OwnedUiSurfaceLease} from "../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import {decodeDocumentArchiveBytes} from "@semio-tech/framework/wire-contracts";
import {receiveMediaExportBytes} from "../../../../🎬️media/🚚️lifecycle/🟦️.ts";
import type {PluginWasmHandle} from "../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import {THUMBNAIL_POLICY_V1, type PictureOutputV1} from "../🟦️.ts";

type ExportHandle = Pick<PluginWasmHandle, "createApp" | "destroyApp" | "loadAppDocumentArchive" | "readAppDocumentIdentity" | "submitMediaExport" | "pollMediaExport" | "cancelMediaExport" | "takeMediaExportChunk">;
type SavedDocumentHandleV1 = Pick<PluginWasmHandle, "createApp" | "destroyApp" | "loadAppDocumentArchive" | "readAppDocumentIdentity">;
type SavedDocumentRequestV1 = Readonly<{handle: SavedDocumentHandleV1; appId: string; instanceId: number; saved: Uint8Array; signal: AbortSignal}>;
type SavedPictureRequestV1 = SavedDocumentRequestV1 & Readonly<{handle: ExportHandle; picture: PictureOutputV1}>;

/** 🧊️ Lends an exact saved archive in its own instance, retiring it before the result leaves its owner. */
export async function withSavedPictureDocumentV1<T>({handle, appId, instanceId, saved, signal}: SavedDocumentRequestV1, use: (detached: number, identity: Awaited<ReturnType<PluginWasmHandle["readAppDocumentIdentity"]>>) => Promise<T>): Promise<T | null> {
  const load = handle.loadAppDocumentArchive;
  if (signal.aborted || load === undefined) return null;
  const original = await handle.readAppDocumentIdentity(instanceId);
  if (signal.aborted) return null;
  if (original.app_instance_id !== instanceId || original.parent_document_id === null) throw new Error("thumbnail.document-owner");
  const archive = decodeDocumentArchiveBytes(saved);
  const detached = await handle.createApp(appId, undefined, signal);
  if (detached === instanceId) throw new Error("thumbnail.document-owner");
  try {
    if (signal.aborted) return null;
    await load.call(handle, detached, archive, signal);
    if (signal.aborted) return null;
    const identity = await handle.readAppDocumentIdentity(detached);
    if (identity.app_instance_id !== detached || identity.parent_document_id !== original.parent_document_id) throw new Error("thumbnail.document-owner");
    const result = await use(detached, identity);
    if (signal.aborted) return null;
    const [source, after] = await Promise.all([handle.readAppDocumentIdentity(instanceId), handle.readAppDocumentIdentity(detached)]);
    if (signal.aborted) return null;
    if (source.app_instance_id !== instanceId || source.parent_document_id !== original.parent_document_id || after.app_instance_id !== detached || after.parent_document_id !== identity.parent_document_id || after.base_revision !== identity.base_revision) throw new Error("thumbnail.document-owner");
    return result;
  } finally {
    await handle.destroyApp(detached);
  }
}

type SavedWindowHandleV1 = SavedDocumentHandleV1 & Pick<PluginWasmHandle, "refreshUi" | "acquireOwnedUiSurface">;
type SavedWindowRequestV1 = Readonly<{handle: SavedWindowHandleV1; appId: string; instanceId: number; saved: Uint8Array; signal: AbortSignal}>;
type WindowRefreshV1 = Readonly<{viewState: PluginUiRefreshRequest["viewState"]; window: NonNullable<PluginUiRefreshRequest["windows"]>[number]}>;

/** 🪟️ Lends the authenticated single-window surface inside the detached saved-document lifetime. The borrower retires all issued scene readers before returning. */
export async function withSavedWindowSurfaceV1<T>(request: SavedWindowRequestV1, window: WindowRefreshV1, use: (lease: OwnedUiSurfaceLease) => Promise<T>): Promise<T | null> {
  return withSavedPictureDocumentV1(request, async detached => {
    const response = await request.handle.refreshUi(detached, {viewState: window.viewState, windows: [window.window]}, {signal: request.signal});
    if (request.signal.aborted) return null;
    if (response.requestedEffects?.length) throw new Error("thumbnail.window-effects");
    const targets = response.windows?.filter(target => target.key === window.window.key) ?? [];
    if (targets.length !== 1) return null;
    const lease = request.handle.acquireOwnedUiSurface(detached, targets[0]);
    if (lease === undefined) return null;
    try {
      if (request.signal.aborted || lease.signal.aborted || !lease.current()) return null;
      const result = await use(lease);
      return request.signal.aborted || lease.signal.aborted || !lease.current() ? null : result;
    } finally {
      await lease.close();
    }
  });
}

/** 🖼️ Exports the saved document from its independently owned instance. */
export async function savedPictureV1({handle, appId, instanceId, picture, saved, signal}: SavedPictureRequestV1): Promise<Uint8Array | null> {
  return withSavedPictureDocumentV1({handle, appId, instanceId, saved, signal}, async (detached, identity) => {
    if (identity.parent_document_id === null) throw new Error("thumbnail.document-owner");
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
  });
}
