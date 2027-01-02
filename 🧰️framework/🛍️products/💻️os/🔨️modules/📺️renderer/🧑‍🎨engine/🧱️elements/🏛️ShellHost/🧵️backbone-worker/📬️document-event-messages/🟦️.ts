import { LOCAL_CATALOG_READY_V1 } from "../../🗂️local-catalog/📥️artifact/generated-folder.ts";
import { supersedeGateV1 } from "../../../🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts";
import { documentSharingKeyV1 } from "../../../../../../🏪️store/👷️worker/🪪️sharing-key/🟦️.ts";
import { documentChangeCountV1 } from "../../🗃️browser-documents/🟦️.ts";
import { personInputSinceV1, recoverOnlyChangedV1 } from "../../🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
import { retireSavedByteFilesV1 } from "../../../🛠️ShellHelpers/🗂️byte-file-import/🟦️.ts";
/** 📬️ The local catalog, identity and document event messages of the backbone worker.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | useBackboneWorker}: each function is one message arm of the backbone worker `onmessage` ladder, moved verbatim. */
import { coveredLoadV1, quietAfterLoadV1 } from "../../🔀️document-switch/🟦️.ts";
import { confirmOpenedV1, reportCancelledOpenV1, reportFailedOpenV1, recoveryFolderV1 } from "../../⚡️host-effects/🛟️document-recovery/🟦️.ts";
import { staticSiteV1 } from "../../../🛠️ShellHelpers/🧊️static-site/🟦️.ts";
import { noteDocumentActivityV1 } from "../../🫀️document-activity/🟦️.ts";
import { guestEditReplaysV1, guestRecoveryTextV1 } from "../../🚑️guest-recovery/🟦️.ts";
import { cancelGuestArchiveProofV1, inspectGuestRecoveryArchiveV1 } from "../../🚑️guest-recovery/📦️archive-proof/🟦️.ts";
import { decodePackValue } from "@semio-tech/framework/packs";
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes, type DocumentArchivePack } from "@semio-tech/framework/wire-contracts";
import { DocumentArchiveFaultError } from "@semio-tech/framework/app-channel";
import { archiveReceiptAcceptsEditIdsV1, type BackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { scopedPresencePeersV1, type ScopedPresencePeerV1 } from "../../👥️presence-scope/🟦️.ts";
import { publishArtifactPresenceRosterV1 } from "../../../👕️canvas-presence/🟦️.ts";
import { programHistoryKeyV1, programHistoryProjectionV1 } from "../../🪟️spawned-program/🟦️.ts";
import { folderPathsV1, unloadedDocumentsV1 } from "../../🚫️unloaded-document/🟦️.ts";
import { browserStoredDocumentsV1, folderStoredDocumentsV1, keepUnloadedDocumentV1, keptDocumentFileNameV1, type StoredDocumentsPortV1 } from "../../🚫️unloaded-document/🗄️keep-stored/🟦️.ts";
import { isBrowserFolderPathV1 } from "../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import { sharedBrowserFolderV1 } from "../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts";
import { downloadMediaExportBlob, downloadMediaExportBytes } from "../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { DOCUMENT_ARCHIVE_FILE_EXTENSION, documentArchiveFileNameV1 } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { foldIdentityEvent } from "@semio-tech/framework/backbone/config-lane";
import { decodeLocalCatalogArchiveV1, foldLocalCatalogEnvelopesV1 } from "../../🗂️local-catalog/🟦️.ts";
import { decodeIdentityValue } from "@semio-tech/framework/config/mutations";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { beginDocumentSourceWorkV1 } from "../../../🛠️ShellHelpers/📝️source-revision/document.ts";
import { documentTransferNoticeTextV1, documentLoadCancelledV1 } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { commandRejectionNoticeV1, appFaultNoticeV1, historyLaneNoticeV1, historyRefusalCodeV1, historyRefusalNoticeV1 } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { EMPTY_SHELL_HISTORY_PROJECTION_V1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { resolveManifestLabel, shellLabel } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { reduceBootstrapUiState, type BootstrapUiState } from "../../🪪️host-bootstrap/🟦️.tsx";
import { encodeSavableArchiveV1, shownSyncStatusV1 } from "../../../🛠️ShellHelpers/💾️saved-state/📏️document-size/🟦️.ts";
import { canonicalSurfaceId, scopeRuntimeKey } from "../../🔐️identity-binding/🟦️.ts";
import type { OpenDocumentSession } from "../../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";
import type { ShellCoreAfterIdentityAndDocumentPorts } from "../../🔒️identity-document-ports/🟦️.ts";
import type { Dispatch, RefObject, SetStateAction } from "../../../⚛️react-port/🟦️.ts";
import { notePendingEdits } from "../../../../../../🏪️store/👷️worker/📮️hub-outbox/📄️page/🟦️.ts";
import { keptWindowConfigsV1 } from "../../../💾️kept-view/🪟️window-configs/🟦️.ts";
import { documentLoadedWholeV1, documentLoadRetryableV1, documentOpeningV1, documentStepsV1, retriedDocumentLoadV1 } from "../../🛟️browser-recovery/🟦️.ts";
import { inspectArchiveByteReferencesV1 } from "../../📤️document-transfer-tabs/📦️archive-byte-references/🟦️.ts";
import { stageShellPortableArchiveV1 } from "../../📤️document-transfer-tabs/📦️portable-export/🟦️.ts";

/** 🗃️ Applies a local catalog document event. */
export function handleLocalCatalogEventMessage({ localCatalogClientInstanceIdRef, localCatalogRef, localDocumentOwnersRef, setLocalCatalog, message }: Pick<ShellCoreAfterIdentityAndDocumentPorts, "localCatalogClientInstanceIdRef" | "localCatalogRef" | "localDocumentOwnersRef" | "setLocalCatalog"> & {
  readonly message: Extract<BackboneWorkerResponse, Readonly<{ kind: "event" }>>;
}) {
  if (localCatalogClientInstanceIdRef.current !== message.clientInstanceId) return;
  const catalogEvent = message.event;
  const waiter = localDocumentOwnersRef.current.get(message.clientInstanceId);
  if (catalogEvent.kind === "documentArchiveReplaced") {
    const archive = catalogEvent.archive;
    const decoded = decodeLocalCatalogArchiveV1(archive);
    if (decoded !== undefined) {
      localCatalogRef.current = decoded;
      setLocalCatalog(decoded);
      globalThis.dispatchEvent(new CustomEvent(LOCAL_CATALOG_READY_V1, { detail: message.clientInstanceId }));
      waiter?.archive?.(archive);
    }
  } else if (catalogEvent.kind === "documentArchiveAbsent") {
    const empty = { documents: [] };
    localCatalogRef.current = empty;
    setLocalCatalog(empty);
    globalThis.dispatchEvent(new CustomEvent(LOCAL_CATALOG_READY_V1, { detail: message.clientInstanceId }));
  } else if (catalogEvent.kind === "remoteMutations") {
    const next = foldLocalCatalogEnvelopesV1(localCatalogRef.current, catalogEvent.envelopes);
    localCatalogRef.current = next;
    setLocalCatalog(next);
  } else if (catalogEvent.kind === "status") {
    waiter?.status?.(catalogEvent.persisted && catalogEvent.pendingMutations === 0 && catalogEvent.writeFailure === undefined);
  }
  return;
}

/** 📬️ Observes readback without consuming events belonging to the current active session. */
export function routeLocalDocumentObserverV1({ localDocumentOwnersRef, openDocumentSessionsRef, message }: Pick<ShellCoreAfterIdentityAndDocumentPorts, "localDocumentOwnersRef" | "openDocumentSessionsRef"> & {
  readonly message: BackboneWorkerResponse;
}): boolean {
  if (message.kind !== "event") return false;
  const owner = localDocumentOwnersRef.current.get(message.clientInstanceId);
  if (owner === undefined) return false;
  if (message.event.kind === "status") owner.status?.(message.event.persisted && message.event.pendingMutations === 0 && message.event.writeFailure === undefined);
  else if (message.event.kind === "documentArchiveAbsent") owner.absent?.();
  else if (message.event.kind === "documentArchiveReplaced" || message.event.kind === "documentArchiveHeld") owner.archive?.(message.event.archive);
  const runtimeKey = message.scope === undefined ? message.documentId : scopeRuntimeKey(message);
  const attached = runtimeKey === null ? undefined : openDocumentSessionsRef.current.get(runtimeKey);
  return attached?.clientInstanceId !== message.clientInstanceId;
}

/** 🪪️ Applies an identity document event. */
export function handleIdentityEventMessage({ identityClientInstanceIdRef, verifiedSessionAuthorityRef, setIdentity, identitySnapshotResolverRef, sessionRefreshRef, message }: Pick<ShellCoreAfterIdentityAndDocumentPorts, "identityClientInstanceIdRef" | "verifiedSessionAuthorityRef" | "setIdentity" | "identitySnapshotResolverRef" | "sessionRefreshRef"> & {
  readonly message: Extract<BackboneWorkerResponse, Readonly<{ kind: "event" }>>;
}) {
  if (identityClientInstanceIdRef.current !== message.clientInstanceId) return;
  const identityEvent = message.event;
  if (identityEvent.kind === "documentArchiveReplaced") {
    const archive = decodeDocumentArchiveBytes(identityEvent.archive);
    const decoded = decodeIdentityValue(decodePackValue(new Uint8Array(archive.parent_pack)));
    if (decoded !== undefined) {
      if (verifiedSessionAuthorityRef.current === null) setIdentity(decoded);
      identitySnapshotResolverRef.current?.(decoded);
      identitySnapshotResolverRef.current = null;
    }
  } else if (identityEvent.kind === "remoteMutations") {
    if (verifiedSessionAuthorityRef.current === null) setIdentity((current) => foldIdentityEvent(current, identityEvent));
    void sessionRefreshRef.current?.refresh();
  }
  return;
}

/** 📇️ The entries of one folder, wherever it is kept. */
function storedDocumentsOfV1(folder: string): StoredDocumentsPortV1 {
  return isBrowserFolderPathV1(folder) ? browserStoredDocumentsV1(folder, sharedBrowserFolderV1()) : folderStoredDocumentsV1(folder);
}

/** 🚫️ Records a document whose stored archive the program did not take, with the ways out its owner offers. */
function tellUnloadedDocumentV1(core: ShellCoreAfterIdentityAndDocumentPorts, sessions: ShellCoreAfterIdentityAndDocumentPorts["openDocumentSessionsRef"], runtimeKey: string, entry: OpenDocumentSession, file: string, cancelled: boolean): void {
  const { readAppDocumentArchive: read, readAppDocumentIdentity: identify } = entry.plugin;
  const folders = folderPathsV1(entry.persistenceBindings);
  const key = { documentId: entry.documentId, folders };
  const save = async (name: string, take: (signal: AbortSignal, progress: (completed: number, total: number | null) => void) => Promise<Uint8Array>, rawName?: string): Promise<void> => {
    const transfer = core.documentTransferRef.current;
    const task = transfer.trackDocumentTransfer(name, entry.session.pluginId);
    try {
      const bytes = await take(task.signal, task.progress);
      task.signal.throwIfAborted();
      let archive: DocumentArchivePack;
      try {
        archive = decodeDocumentArchiveBytes(bytes);
      } catch (error) {
        if (rawName === undefined) throw error;
        downloadMediaExportBytes(rawName, "application/octet-stream", bytes);
        return;
      }
      const references = await inspectArchiveByteReferencesV1(entry.plugin, entry.session.app, archive, task);
      const portable = await stageShellPortableArchiveV1(bytes, references, task);
      task.signal.throwIfAborted();
      downloadMediaExportBlob(name, portable);
    } catch (error) {
      if (!task.signal.aborted) console.error("[os-shell] a recovery document could not be downloaded", name, error);
      transfer.notifyDocumentTransfer(task.signal.aborted ? "export-cancelled" : "export-failed", name, task.signal.aborted ? "info" : "error");
    } finally {
      task.finish();
    }
  };
  const keep = (folder: string): void =>
    void keepUnloadedDocumentV1(unloadedDocumentsV1, key, {
      stored: storedDocumentsOfV1(folder),
      present: async () => {
        if (sessions.current.get(runtimeKey) === entry) core.closeDocumentRef.current(runtimeKey, entry.clientInstanceId);
        const documentId = (await identify(entry.session.instanceId)).parent_document_id;
        const bytes = documentId === null ? null : encodeSavableArchiveV1(await read!(entry.session.instanceId));
        if (documentId === null || bytes === null) throw new Error("stored-document.present-unsavable");
        return { documentId, bytes };
      },
      attach: async (documentId) => {
        const receipt = await core.openDocumentRef.current({ ...entry.openingReference, documentId }, entry.persistenceBindings, { plugin: entry.plugin, session: entry.session, programHoldsDocument: true });
        if (receipt === null) return false;
        documentOpeningV1.released(entry.documentId);
        core.keptDocumentFolderRef.current({ documentId, pluginId: entry.session.pluginId, appId: entry.session.app.id, folder: { kind: "path", path: folder } }, entry.documentId);
        return true;
      },
      download: (keptId, bytes) => save(keptDocumentFileNameV1(keptId, DOCUMENT_ARCHIVE_FILE_EXTENSION), async () => bytes, keptDocumentFileNameV1(keptId, ".bin")),
      now: () => new Date(),
    });
  unloadedDocumentsV1.mark({
    ...key, name: folders.length === 0 ? file : `${file} (${folders.join(", ")})`, cancelled,
    ...(read && entry.scope === undefined && folders[0] !== undefined ? { keep: () => keep(folders[0]!) } : {}),
    ...(read ? { copy: () => void save(documentArchiveFileNameV1(entry.session.app.id, new Date()), async (signal, progress) => encodeDocumentArchiveBytes(await read(entry.session.instanceId, signal, progress))) } : {}),
    reload: () => void core.openDocumentRef.current(entry.openingReference, entry.persistenceBindings, { plugin: entry.plugin, session: entry.session }),
  });
}

const probedStoredDocumentsV1 = new WeakSet<OpenDocumentSession>();

/** 🧾️ A folder read failed: when the stored bytes themselves are no document archive, the document is unloaded like one its program refused, not left waiting. */
async function tellUnreadableStoredDocumentV1(core: ShellCoreAfterIdentityAndDocumentPorts, sessions: ShellCoreAfterIdentityAndDocumentPorts["openDocumentSessionsRef"], runtimeKey: string, entry: OpenDocumentSession, file: string): Promise<void> {
  const folder = folderPathsV1(entry.persistenceBindings)[0];
  if (folder === undefined || probedStoredDocumentsV1.has(entry)) return;
  probedStoredDocumentsV1.add(entry);
  try {
    const bytes = await storedDocumentsOfV1(folder).read(entry.documentId);
    if (bytes === null || sessions.current.get(runtimeKey) !== entry) return;
    try {
      decodeDocumentArchiveBytes(bytes);
    } catch {
      entry.persistence.suspend();
      tellUnloadedDocumentV1(core, sessions, runtimeKey, entry, file, false);
      core.closeDocumentRef.current(runtimeKey, entry.clientInstanceId);
    }
  } catch (error) {
    console.warn("[os-shell] a stored document could not be probed", entry.documentId, error);
  } finally {
    probedStoredDocumentsV1.delete(entry);
  }
}

/** 📨️ Routes a document event to its open session: status, presence, backbone, archive, command outcome and conflict. */
export function handleDocumentEventMessage({ openDocumentSessionsRef, dispatch, receiveDocumentBackbone, uiTerminologyRef, uiLocaleRef, showTransientNoticeRef, closeDocumentRef, documentArchivePorts, failDocumentBackbone, historyStore, sessionRef, message, setPresencePeersByRuntimeKey, core, rebootstrapDiscardedSessionsRef, setBootstrapUiByDocument, archiveApplicationReceipt }: Pick<ShellCoreAfterIdentityAndDocumentPorts, "openDocumentSessionsRef" | "dispatch" | "receiveDocumentBackbone" | "uiTerminologyRef" | "uiLocaleRef" | "showTransientNoticeRef" | "closeDocumentRef" | "documentArchivePorts" | "failDocumentBackbone" | "historyStore" | "sessionRef"> & {
  readonly message: BackboneWorkerResponse;
  readonly archiveApplicationReceipt?: (status: "applied" | "unavailable", coveredLocalEditIds?: readonly string[]) => void;
  readonly setPresencePeersByRuntimeKey: Dispatch<SetStateAction<Readonly<Record<string, readonly ScopedPresencePeerV1[]>>>>;
  readonly core: ShellCoreAfterIdentityAndDocumentPorts;
  readonly rebootstrapDiscardedSessionsRef: RefObject<Map<string, ActiveSession>>;
  readonly setBootstrapUiByDocument: Dispatch<SetStateAction<BootstrapUiState>>;
}) {
  if (message.kind !== "event") return;
  const runtimeKey = message.scope === undefined ? message.documentId : scopeRuntimeKey(message);
  if (runtimeKey === null) { archiveApplicationReceipt?.("unavailable"); return; }
  const entry = openDocumentSessionsRef.current.get(runtimeKey);
  if (!entry || entry.clientInstanceId !== message.clientInstanceId) { archiveApplicationReceipt?.("unavailable"); return; }
  const { event } = message;
  if (event.kind === "documentArchiveHeld" || event.kind === "documentArchiveReplaced") {
    if (entry.heldArchive !== event.archive) cancelGuestArchiveProofV1(entry);
    entry.heldArchive = event.archive;
  }
  if (event.kind === "status") entry.pendingMutations = event.pendingMutations;
  if (event.kind === "documentEditsStored") return void entry.unwritten?.written(event.ids);
  if (event.kind === "documentEditGroup") return void entry.unwritten?.bindGroup(event.digest, event.ids);
  const replayKey = documentSharingKeyV1(entry.persistenceBindings ?? [], runtimeKey);
  const replayUnwritten = (): void => guestEditReplaysV1.deliver(replayKey, (edit) => receiveDocumentBackbone(runtimeKey, entry, edit));
  const trackProof = () => core.documentTransferRef.current.trackDocumentTransfer(guestRecoveryTextV1(uiLocaleRef.current).checkingSavedEdits, entry.session.pluginId);
  if (event.kind === "documentArchiveHeld") {
    entry.persistence.held(event.archive);
    const browser = entry.scope === undefined ? entry.persistenceBindings.find(binding => binding.kind === "browser") : undefined;
    if (browser?.epoch !== undefined) {
      const current = () => openDocumentSessionsRef.current.get(runtimeKey) === entry &&
        entry.persistenceBindings.includes(browser) && !core.documents.browserWriteGoneV1(browser);
      void retireSavedByteFilesV1(entry, () => core.documents.savedBrowserBlobHashesV1(browser.key ?? entry.documentId), current,
        (hashes, release) => core.documents.withSavedBrowserBlobCustodyV1(browser.key ?? entry.documentId, hashes, current, release))
        .catch(error => console.warn("[os-shell] a saved byte file could not be retired", error));
    }
    void inspectGuestRecoveryArchiveV1(entry, replayKey, event.archive, false, () => openDocumentSessionsRef.current.get(runtimeKey) === entry, trackProof);
    return;
  }
  if (event.kind === "status") {
    const status = event;
    notePendingEdits(runtimeKey, status.pendingMutations, status.remote.kind !== "detached");
    noteDocumentActivityV1(entry, { persisted: status.persisted, pendingMutations: status.pendingMutations, remote: status.remote, ...(status.writeFailure === undefined ? {} : { writeFailure: status.writeFailure }) });
    (window as unknown as { semioWgpuHubProjection?: { publishDocumentStatus: (documentKey: string, remote: typeof status.remote | null) => boolean } }).semioWgpuHubProjection?.publishDocumentStatus(runtimeKey, status.remote);
    entry.status = { persisted: event.persisted, pendingMutations: event.pendingMutations, remote: event.remote, ...(event.localOnly === undefined ? {} : { localOnly: event.localOnly }), ...(event.writeFailure === undefined ? {} : { writeFailure: event.writeFailure }), ...(event.payloadTransfer === undefined ? {} : { payloadTransfer: event.payloadTransfer }), ...(event.blobUpload === undefined ? {} : { blobUpload: event.blobUpload }) };
    dispatch({ type: "SET_SYNC_STATUS_FOR_DOCUMENT", documentId: runtimeKey, status: shownSyncStatusV1(entry.status, entry.tooLarge, entry.persistence.owing, entry.persistence.stalled) });
    if (event.writeFailure?.code === "folder-unreadable") void tellUnreadableStoredDocumentV1(core, openDocumentSessionsRef, runtimeKey, entry, resolveManifestLabel(entry.session.app.label, uiTerminologyRef.current, uiLocaleRef.current) || entry.session.app.id);
  } else if (event.kind === "presence") {
    const peers = entry.scope === undefined ? [] : scopedPresencePeersV1(message, entry.scope, entry.session.app.dialect ? canonicalSurfaceId(entry.session.app.dialect, entry.session.app.role) : null);
    setPresencePeersByRuntimeKey((current) => {
      if (current[runtimeKey] === peers) return current;
      return { ...current, [runtimeKey]: peers };
    });
    publishArtifactPresenceRosterV1(runtimeKey, event.peers);
  } else if (event.kind === "documentBackbone") {
    receiveDocumentBackbone(runtimeKey, entry, event.message);
  } else if (event.kind === "documentArchiveReplaced") {
    const capturedPlugin = entry.plugin, capturedSession = entry.session;
    const sourceWork = beginDocumentSourceWorkV1({
      owners: core.localDocumentOwnerRegistry, sources: core.localSourceRevisions,
      refresh: (plugin, instanceId) => core.localSourceRefreshRef.current(plugin, instanceId),
    }, { pluginId: entry.session.pluginId, appId: entry.session.app.id, sessionInstanceId: entry.session.instanceId, runtimeKey, clientInstanceId: entry.clientInstanceId }, entry.plugin);
    const archiveBytes = event.archive;
    const file = supersedeGateV1(core.sessionRef).documentName(resolveManifestLabel(entry.session.app.label, uiTerminologyRef.current, uiLocaleRef.current) || entry.session.app.id);
    const tellUnsaved = (cancelled: boolean): void => tellUnloadedDocumentV1(core, openDocumentSessionsRef, runtimeKey, entry, file, cancelled);
    void (async () => {
      let applied = false;
      let coveredLocalEditIds: readonly string[] = [];
      try {
        const archive = decodeDocumentArchiveBytes(archiveBytes);
        const held = () => openDocumentSessionsRef.current.get(runtimeKey) === entry;
        const unchanged = core.documents.takesLoadedArchiveV1(`${entry.plugin.pluginId}:${entry.session.instanceId}`, archiveBytes);
        const merge = async (value: DocumentArchivePack) => {
          if (unchanged) return { kind: "merged" as const, merged: 0, ahead: 0 };
          if (!entry.plugin.mergeAppDocumentArchive) throw new Error("document-backbone.archive-merger-unavailable");
          const merger = entry.plugin.mergeAppDocumentArchive;
          await core.keyboard.held.finishFor(entry.plugin.pluginId, entry.session.instanceId);
          if (!held()) throw new DOMException("document.replaced", "AbortError");
          const release = core.documentLoadGateRef.current.begin(entry.plugin.pluginId, entry.session.instanceId);
          try {
            return await coveredLoadV1(core.documents.documentSwitchesV1, async (signal) => {
              const merged = await merger(entry.session.instanceId, value, signal);
              await quietAfterLoadV1(entry.plugin, entry.session.instanceId);
              return merged;
            });
          } finally {
            release();
          }
        };
        const folder = staticSiteV1() ? recoveryFolderV1(entry.persistenceBindings) : undefined;
        const detach = async (failure: Readonly<{ error: unknown }> | null): Promise<void> => {
          if (!held()) return;
          if (failure === null && folder !== undefined) await reportCancelledOpenV1({ fetch: (input, init) => fetch(input, init) }, folder.path, message.documentId);
          if (failure !== null && folder !== undefined && !documentLoadRetryableV1(failure.error)) {
            console.error("[os-shell] the document did not open; an earlier copy takes its place", message.documentId, failure.error instanceof Error ? failure.error.message : String(failure.error));
            await reportFailedOpenV1({ fetch: (input, init) => fetch(input, init) }, folder.path, message.documentId);
            globalThis.location.reload();
            return;
          }
          if (failure !== null) {
            console.error("[os-shell] a folder read-back could not be restored", message.documentId, failure.error instanceof Error ? failure.error.message : String(failure.error));
            const told = failure.error instanceof DocumentArchiveFaultError && failure.error.fault !== null ? appFaultNoticeV1(failure.error.fault, entry.session.app, uiTerminologyRef.current) : null;
            if (told === null) core.documentTransferRef.current.notifyDocumentTransfer("load-failed", file, "error");
            else showTransientNoticeRef.current(told.text, "error", told.code);
          }
          core.documentTransferRef.current.notifyDocumentTransfer("folder-detached", file, "info");
          closeDocumentRef.current(runtimeKey, entry.clientInstanceId);
          if (core.shellStateRef.current.sync.syncBackboneUri === `actor://${runtimeKey}`) {
            dispatch({ type: "SET_SYNC_BACKBONE_URI", value: null });
            dispatch({ type: "SET_SYNC_CARD_KIND", value: null });
          }
        };
        const ports = documentArchivePorts(entry.plugin, entry.session, held, entry.cancel?.signal, (completed, total) => { if (held()) documentOpeningV1.counted(entry.documentId, completed, total); });
        /** 🚪️ A folder document counts as open only when the program holds all of it; a load that fails is refused like any other, under the recovery panel. */
        const load = async (value: DocumentArchivePack): Promise<boolean> => {
          if (!held()) throw new DOMException("document.replaced", "AbortError");
          const cancellation = entry.cancel, cancel = cancellation === undefined ? undefined : () => { if (held()) cancellation.abort(); };
          documentOpeningV1.loading(entry.documentId, { original: archiveBytes, steps: documentStepsV1(globalThis.localStorage, entry.documentId), ...(cancel === undefined ? {} : { cancel }) });
          const loaded = await retriedDocumentLoadV1(async () => {
            cancellation?.signal.throwIfAborted();
            if (!held()) throw new DOMException("document.replaced", "AbortError");
            return ports.load(value);
          }, (attempt) => { if (held()) documentOpeningV1.retrying(entry.documentId, attempt); });
          cancellation?.signal.throwIfAborted();
          if (loaded && entry.plugin.readAppDocumentArchive && !documentLoadedWholeV1(value, await entry.plugin.readAppDocumentArchive(entry.session.instanceId))) throw new Error("document-backbone.archive-incomplete");
          cancellation?.signal.throwIfAborted();
          if (loaded) await keptWindowConfigsV1.restore(entry.plugin, entry.session.instanceId, runtimeKey);
          cancellation?.signal.throwIfAborted();
          if (cancel !== undefined && held()) documentOpeningV1.disarm(entry.documentId, cancel);
          return loaded;
        };
        const shownWhole = async (): Promise<void> => {
          if (!held()) return;
          documentOpeningV1.drawing(entry.documentId);
          await ports.refresh();
          if (held()) documentOpeningV1.opened(entry.documentId);
        };
        const refuse = async (failure: Readonly<{ error: unknown }> | null): Promise<void> => {
          if (held()) {
            if (failure !== null) documentOpeningV1.failed(entry.documentId, archiveBytes);
            else documentOpeningV1.opened(entry.documentId);
            tellUnsaved(failure === null);
          }
          await detach(failure);
        };
        const { plugin, session } = entry;
        const recover = !entry.persistenceBindings.some((binding) => binding.kind === "browser" && binding.epoch !== undefined) ? undefined : (stored: DocumentArchivePack) => core.documents.recoverBrowserDocumentV1({
          schema: entry.openingReference.schema, locale: uiLocaleRef.current, stored: encodeDocumentArchiveBytes(stored),
          handle: plugin, app: session.app, instanceId: session.instanceId, current: held, signal: entry.cancel?.signal ?? new AbortController().signal,
          program: async () => {
            if (!plugin.readAppDocumentArchive) throw new Error("document-backbone.archive-reader-unavailable");
            return encodeDocumentArchiveBytes(await plugin.readAppDocumentArchive(session.instanceId));
          },
          tell: (sentence) => showTransientNoticeRef.current(sentence, "error", "document.recovered"),
        });
        const changes = () => (personInputSinceV1(entry.persistence.openedAt) ? documentChangeCountV1(programHistoryProjectionV1(historyStore.get(), programHistoryKeyV1(session), EMPTY_SHELL_HISTORY_PROJECTION_V1)) : 0);
        const outcome = await entry.readBack.archive(archive, held, { ...ports, load, refresh: shownWhole, merge, cancelled: documentLoadCancelledV1, detach: refuse, recover: recover === undefined ? undefined : recoverOnlyChangedV1(changes, recover) });
        sourceWork?.admit(undefined);
        if (held()) documentOpeningV1.opened(entry.documentId);
        if (outcome === "superseded" && held() && !entry.persistence.writable && !entry.readBack.pending) return tellUnsaved(true);
        if (outcome !== "held") return;
        if (folder !== undefined) {
          void confirmOpenedV1({ fetch: (input, init) => fetch(input, init), storage: globalThis.localStorage, locale: uiLocaleRef.current }, folder.path, message.documentId).then((notice) => {
            if (notice !== null) showTransientNoticeRef.current(notice, "warning", "document.recovered");
          });
        }
        if (openDocumentSessionsRef.current.get(runtimeKey) !== entry) return;
        unloadedDocumentsV1.loaded(entry.documentId, folderPathsV1(entry.persistenceBindings));
        replayUnwritten();
        const discarded = rebootstrapDiscardedSessionsRef.current.get(runtimeKey);
        if (discarded) {
          rebootstrapDiscardedSessionsRef.current.delete(runtimeKey);
          dispatch({ type: "SET_SESSION", value: (current) => current ?? discarded });
        }
        setBootstrapUiByDocument((current) => reduceBootstrapUiState(current, { kind: "snapshot-replaced", documentId: message.documentId, ...(message.scope === undefined ? {} : { scope: message.scope }) }));
        const proveLocal = archiveApplicationReceipt !== undefined && message.archiveNeedsEditProof === true;
        if (proveLocal || guestEditReplaysV1.edits(replayKey).length) coveredLocalEditIds = await inspectGuestRecoveryArchiveV1(entry, replayKey, archiveBytes, proveLocal, held, trackProof);
        applied = guestEditReplaysV1.edits(replayKey).length === 0;
      } catch (replacementError) {
        if (openDocumentSessionsRef.current.get(runtimeKey)?.clientInstanceId !== message.clientInstanceId) return;
        console.error("[os-shell] a folder read-back could not be restored", message.documentId, replacementError instanceof Error ? replacementError.message : String(replacementError));
        if (!entry.persistence.writable) tellUnsaved(false);
        if (entry.creationMount !== null) {
          failDocumentBackbone(runtimeKey, entry, replacementError);
          return;
        }
        entry.rejectReady(replacementError instanceof Error ? replacementError : new Error(String(replacementError)));
        setBootstrapUiByDocument((current) => reduceBootstrapUiState(current, {
          kind: "artifact-bootstrap-failed",
          documentId: message.documentId,
          clientInstanceId: message.clientInstanceId,
          ...(message.scope === undefined ? {} : { scope: message.scope }),
          code: "invalid-bootstrap",
          message: (replacementError instanceof DocumentArchiveFaultError && replacementError.fault !== null ? appFaultNoticeV1(replacementError.fault, entry.session.app, uiTerminologyRef.current)?.text : undefined)
            ?? documentTransferNoticeTextV1("load-failed", supersedeGateV1(core.sessionRef).documentName(resolveManifestLabel(entry.session.app.label, uiTerminologyRef.current, uiLocaleRef.current) || entry.session.app.id), uiLocaleRef.current),
          retryable: false,
        }));
      } finally {
        sourceWork?.finish();
        const current = openDocumentSessionsRef.current.get(runtimeKey) === entry && entry.plugin === capturedPlugin && entry.session === capturedSession;
        if (applied && current) archiveApplicationReceipt?.("applied", entry.heldArchive === archiveBytes && archiveReceiptAcceptsEditIdsV1(coveredLocalEditIds) ? coveredLocalEditIds : undefined);
        else archiveApplicationReceipt?.("unavailable");
      }
    })();
  } else if (event.kind === "documentArchiveAbsent") {
    documentOpeningV1.opened(entry.documentId);
    void entry.readBack.absent().then(() => {
      if (entry.persistence.writable) unloadedDocumentsV1.loaded(entry.documentId, folderPathsV1(entry.persistenceBindings ?? []));
    }).then(replayUnwritten).catch(error => failDocumentBackbone(runtimeKey, entry, error));
  } else if (event.kind === "commandOutcome") {
    if (event.outcome.kind === "rejected") {
      const notice = commandRejectionNoticeV1(event.outcome);
      console.warn("[os-shell] a command batch was refused", message.documentId, event.outcome.code, event.outcome.reason, event.outcome.detail ?? {});
      showTransientNoticeRef.current(notice.text, notice.kind, notice.code);
    }
    else if (event.outcome.kind === "transformed") showTransientNoticeRef.current(shellLabel("ui.conflict.hubTransformed"), "info", "sync.command.transformed");
  } else if (event.kind === "conflict") {
    console.warn("[os-shell] sync conflict", message.documentId, event.message);
    const refusal = historyRefusalCodeV1(event.code);
    const notice = refusal !== null ? historyRefusalNoticeV1(refusal) : historyLaneNoticeV1({ code: typeof event.code === "string" ? event.code : undefined }, programHistoryProjectionV1(historyStore.get(), programHistoryKeyV1(sessionRef.current), EMPTY_SHELL_HISTORY_PROJECTION_V1).editCount);
    if (notice !== null) showTransientNoticeRef.current(notice.text, notice.kind, notice.code);
  }
}
