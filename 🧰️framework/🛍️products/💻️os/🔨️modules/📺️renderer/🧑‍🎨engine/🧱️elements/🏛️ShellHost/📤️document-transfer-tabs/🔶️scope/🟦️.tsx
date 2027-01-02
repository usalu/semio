/** 🔶️ The scope phase of useDocumentTransferAndTabs. */
import { restoreShellMenuFocusV1 } from "../../../🎯️focus-return/🟦️.ts";
import { exportByteReferencesV1 } from "../📤️export-references/🟦️.ts";
import { boundOpenRefusedV1, documentLibraryModeV1, folderListedDocumentV1, folderStoreRefusedV1 } from "../../🗂️local-documents/🚧️library-mode/🟦️.ts";
import { boundPickedFileFlowV1, type NaturalBindV1 } from "../../📥️open-and-bind/🟦️.ts";
import { dispatchNaturalBindV1 } from "../../📥️open-and-bind/receipt.ts";
import { hashArchivedArtifactV1, hashKeptArtifactV1, verifyKeptArtifactV1 } from "../../🔗️linked-artifact-source/🟦️.ts";
import { unthrottledPause } from "@semio-tech/framework/async/continuation";
import { programContentAbandonedV1, programRetirementKeepsDocumentV1, retirementSkipPersistenceV1, settleProgramRetirementsV1, type ProgramRetirementOwnerV1 } from "../../🚪️program-retirement/🟦️.ts";
import { examplesForApp, NATURAL_FILE_PORT_ID, parseSurfaceAppId, type AppDefinition, type Severity } from "@semio-tech/framework";
import { decodePackValue } from "@semio-tech/framework/packs";
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES, decodeDocumentArchiveBytes, encodeDocumentArchiveBytes, type DocumentArchivePack } from "@semio-tech/framework/wire-contracts";
import { openPortableArchiveBlobV1 } from "../../../../../../📡️spr/🧵️channel/📦️archive/📦️portable/🌐️browser/🟦️.ts";
import { createBlobPageAccumulator } from "../../../../../../🏪️store/📦️blob/📄️pages/🟦️.ts";
import { BYTE_CONTENT_TREE } from "../../../../../../🏪️store/📦️blob/🌳️closure/🧱️bytes/🟦️.ts";
import { archiveByteFileRootsV1, archiveByteFileStoreV1, keepRestoredArchiveFilesV1, restoreArchiveByteFilesV1 } from "../🫧️byte-files/🟦️.ts";
import { archiveByteFileLinesV1, inspectArchiveByteReferencesV1, inspectPortableArchiveV1, knownByteReferencesV1, readCurrentByteReferencesV1, PortableArchiveReadbackErrorV1 } from "../📦️archive-byte-references/🟦️.ts";
import { stageShellPortableArchiveV1 } from "../📦️portable-export/🟦️.ts";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import type { OpenDocumentSession } from "../../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";
import { NATURAL_SOURCE_TRANSPORT_MAXIMUM_BYTES } from "../../../🔌️PluginRuntime/📚️natural-source/🟦️.ts";
import { naturalFileIntakeV1 } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/📄️natural-file-format.ts";
import { archiveExcessV1, documentTooLargeLabelV1, documentTooLargeTextV1, encodedArchiveExcessV1, holdViewOnlyV1, isViewOnlyV1, tellDocumentTooLargeV1 } from "../../../🛠️ShellHelpers/💾️saved-state/📏️document-size/🟦️.ts";
import { saveNewestRevisionV1 } from "../../../🛠️ShellHelpers/💾️natural-save-settle/🟦️.ts";
import { DOCUMENT_ARCHIVE_FILE_EXTENSION, DOCUMENT_ARCHIVE_MEDIA_TYPE, documentArchiveFileNameV1, beginDocumentTransferV1, naturalFileSaveNameV1, naturalFileFormatV1, matchesGeneratedMediaImportV1, naturalFileConvertsV1, naturalMediaDescriptorMatchesV1, openNaturalFileWithSecretV1, documentTransferNoticeTextV1, documentTransferNoticeCodeV1, documentTransferProgressTextV1, documentExportFailureNoticeV1, documentLoadCancelledV1, DOCUMENT_TRANSFER_RETRY_LABEL_V1, type DocumentTransferNoticeV1, type DocumentTransferDetailV1 } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { invokeNaturalFileActionV1, naturalFileEntryV1, naturalFileRefusalV1, naturalFileToldV1 } from "../../⚡️host-effects/📥️document-load-effects/📚️natural-file-action/🟦️.ts";
import { appFaultNoticeV1, settledFaultNoticeV1 } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { isOpenSecretRefusalV1, naturalFileMediaInputV1, withOpenSecretV1 } from "../../../🛠️ShellHelpers/🎞️media-import/🟦️.ts";
import { NATURAL_FILE_BROWSER_READ_CHUNK_BYTES_V1, readBlobBytesBoundedV1, requestFileSelectionV1, downloadMediaExportBlob, downloadMediaExportBytes, shellSegmentedDownloadSinkFactory } from "../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { staticSiteV1 } from "../../../🛠️ShellHelpers/🧊️static-site/🟦️.ts";
import { importedDocumentNameV1, keepShownProgramV1 } from "../../../📚️DocumentLibrary/📥️imported/🟦️.ts";
import { librarySupersedeTargetV1, supersededForNewDocumentV1, supersedeGateV1, type SupersedeSaveV1 } from "../../../🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts";
import { captureSupersedeTargetV1, deliverSupersedeArchiveV1 } from "../../../🛠️ShellHelpers/🧊️static-site/🚧️supersede/owner.ts";
import { liveChromeTargetV1 } from "../../🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts";
import { buildSpacePanelState, parsePanelState, studioPanelFocusingSpawned } from "../../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import { type PluginWasmHandle } from "../../../🔌️PluginRuntime/🟦️.tsx";
import { documentTransferTasksV1, type TaskManagerDocumentTransferV1, type TaskManagerArchiveLoadV1 } from "../../../🧵️TaskManager/🟦️.tsx";
import { resolveManifestLabel } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { openExtensionRouteV1, openFileExtensionsV1, openWithCandidatesV1, openWithOwnerCurrentV1, openWithOwnerIdV1 } from "../../🧭️open-with/🟦️.ts";
import { openPickedFileV1, type PickedFileFlowPortV1, pickedFileOtherEntryTextV1, pickedFileRefusalCodeV1, pickedFileRefusalTextV1, readPickedFileHeadV1, readPickedFileRangeV1, routePickedFileV1, PickedFileRefusedV1 } from "../../📂️picked-file-opening/🟦️.ts";
import { spacePanelOwnerLeafIdV1 } from "../../🧱️built-node-stores/🟦️.ts";
import type { ShellCoreAfterThemeDriverSettings } from "../../🎨️theme-driver-settings/🟦️.tsx";
import { admitLocalDocument, retireLocalDocument, type LocalDocument } from "@semio-tech/framework/config/mutations";
import { createNewDocumentV1, rememberNewDocumentFallbackV1, emptyDocumentArchiveV1, settleNewDocumentActionV1, NEW_DOCUMENT_COMMAND_V1, newDocumentViewStateV1, offersNewDocumentV1 } from "../../🆕️new-document/🟦️.ts";
import { encodeWindowActionInvocation } from "../../📨️window-invocation/🟦️.ts";
import { appOffersRegisteredExamples, buildActiveExampleAction, EMPTY_EXAMPLE_ID } from "../../../🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
import { coerceWireBytes } from "../../../🔌️PluginRuntime/🟦️.tsx";
import { guestSuccessorsV1 } from "../../🚑️guest-recovery/🟦️.ts";
import { autosaveReleaseV1, releasedDocumentsV1, documentNameV1, freeDocumentNameV1 } from "../../🗂️local-documents/🟦️.ts";
import { localArtifactAdmissionV1 } from "../../🗂️local-catalog/📥️artifact/🟦️.ts";
import { canKeepGeneratedFolderArtifactV1, notifyGeneratedFolderPublicationPendingV1, recordGeneratedFolderCatalogV1, generatedFolderCatalogReadyV1 } from "../../🗂️local-catalog/📥️artifact/generated-folder.ts";
import { keepArtifactOpeningV1 } from "../../🗂️local-catalog/📥️artifact/💾️opening/🟦️.ts";
import { uniqueLibraryAttachmentV1 } from "../../🪟️spawned-program/document-owner.ts";
import { programHistoryKeyV1, programHistoryProjectionV1, programTimeTravelActiveV1, spawnedProgramViewStateV1, spawnedWindowInstanceIdV1 } from "../../🪟️spawned-program/🟦️.ts";
import { shellUncommittedEditCountV1, typedOperationCancellationActionV1 } from "../../🏁️operation-settle/🟦️.ts";
import { EMPTY_SHELL_HISTORY_PROJECTION_V1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { localizedLabelTextV1 } from "../../📣️replay-refusal/🟦️.ts";
import { openedProgramPublicationV1 } from "../../📂️opened-program/🟦️.ts";
import { localFolderAutosavePathV1 } from "../../📎️local-folders/🟦️.tsx";
import { KEPT_OPEN_RETIREMENT_DEADLINE_MS_V1, KEPT_OPEN_RETIREMENT_POLL_MS_V1, keptOpenRouteV1, localCatalogBindingV1, retiredBrowserAutosaveCatalogEntryV1 } from "../../🗂️local-catalog/🟦️.ts";
import { LOCAL_CATALOG_WRITE_DEADLINE_MS_V1, sameLocalDocumentArchiveV1 } from "../../🗂️local-catalog/🟦️.ts";
import { awaitVerifiedReadbackV1 } from "../../🗂️local-catalog/💾️acknowledgment/🟦️.ts";
import { FOLDER_ENDPOINT_PATH } from "../../../../../../🏪️store/👷️worker/⚙️constants/🟦️.ts";
import { browserDocumentKeyV1, isBrowserFolderPathV1 } from "../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import { sharedBrowserFolderV1 } from "../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts";
import { readSignedDocumentArchiveSnapshotV1, readSignedDocumentArchiveV1 } from "../📦️signed-archive/🟦️.ts";
import { documentHeldByAnotherInstanceV1, readDetachedDocumentArchiveV1 } from "../../🗂️local-catalog/🪞️detached-copy/🟦️.ts";
import { readOwnedDocumentArchiveV1, sameOwnedArchiveV1 } from "../../🗄️shell-uri-documents/🔸️open-document/🔏️archive-owner/🟦️.ts";
import { encodeBackboneWorkerRequest } from "@semio-tech/framework/backbone";
import { selectedMediaFileVariantV1, type MediaFileExportOperationV1, declaredMediaFileExportV1, declaredNaturalMediaFileExportV1, downloadDeclaredMediaFileV1, deliverNaturalMediaFileV1, type MediaFileExportActionIdV1 } from "../../../../🎬️media/📤️file/🟦️.ts";
import { shellBrowserDocumentsV1 } from "../../../📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import { quiesceSessionWorkV1 } from "../../🔀️surface-switch/🟦️.ts";
import { awaitSnapshotGestureReleaseV1, runAfterGestureLanesV1 } from "../../🎯️input-ledger/🟦️.ts";
import { readViteSEnv } from "../../🔐️identity-binding/🟦️.ts";

/** 🔷 Builds scope, localDocumentOwnerRegistry, hostMode, dispatch of useDocumentTransferAndTabs. */
export function buildScopeState({ core, currentOwner }: { readonly core: ShellCoreAfterThemeDriverSettings; readonly currentOwner: (target: ActiveSession) => boolean }) {
  const {
    scope, localDocumentOwnerRegistry, hostMode, dispatch, loadedPlugins, session, uiLocale, uiTerminology,
    uiKeybindingOverrides, hostApp, landingAppId, hostAppId, spacePrograms, appLabelsOverlay, openWithFocusRole,
    clipboardFragmentRef, clipboardQueue, panelTreeConfigCacheRef, treeWindowGeneration, treeWindowHost, agentBridge, uiLocaleRef,
    showTransientNoticeRef, openDocumentSessionsRef, browserActorUiByRuntimeKeyRef, browserActorUiVersion,
    foldSpaceDirectoryRef, panel, focusedApp, focusedSpawnedId, focusedPanelBodyStores, focusedWindowInstancesRef,
    activeUtilityByWindowIdRef, activeToolIdRef, utilityGenerationFor, toolGeneration, activeWindowIdRef,
    effectiveModeLayoutRef, actionPaneExpandedByWindowIdRef, actionPaneStagedArgsByKeyRef, updateSpacePanel,
    resolveSyncTargetSession, updateSpacePanelFrom, onAction, onActionStable, onBrowserActorIntent, dispatchSetDefaultApp,
    dispatchClearDefaultApp, openArtifactWithAppRef, openWithEntries, showTransientNotice, frameworkSettingsTab,
    taskManagerListenersRef, documentTransfersRef, documentTransferFlightRef, documentTransferTasksRef
  } = core;
  //#region FrameworkOsShell
  //#region 📤️DocumentTransfer
  const transferInFlightRef = documentTransferFlightRef;
  /** 🪟️ Focuses a freshly created program instance in the space panel, built from the latest panel at commit time; `false` when no session is mounted. A standalone program host has no host app, so its first panel comes from the mounted session's own app. */
  const focusSpawnedProgram = (spawned: { readonly pluginId: string; readonly appId: string; readonly instanceId: number; readonly label: string | undefined; readonly breadcrumb: readonly string[] | undefined }): boolean =>
    updateSpacePanelFrom((latest) => studioPanelFocusingSpawned(latest ?? buildSpacePanelState([], spacePanelOwnerLeafIdV1(hostApp, core.sessionRef.current?.app)), {
      id: `${spawned.pluginId}-${spawned.instanceId}`,
      pluginId: spawned.pluginId,
      instanceId: spawned.instanceId,
      appId: spawned.appId,
      label: spawned.label ?? spawned.appId,
      breadcrumb: spawned.breadcrumb ?? [],
    }));
  /** 📂️ Shows the program of a document the user opened ({@link openedProgramPublicationV1}): a host focuses it as a tab; a standalone program host adopts it as its one program through the session switch, which persists and retires the predecessor, so every window of the layout follows the opened document. The predecessor's uncommitted edits are checkpointed first, while it still owns the canvas: the check-in that runs once the session changed would address the program that replaced it and be refused. `false` when it could not be shown. */
  const publishOpenedProgram = async (opened: Readonly<{ handle: PluginWasmHandle; app: AppDefinition; instanceId: number; label: string | undefined; breadcrumb: readonly string[] | undefined }>, task: Readonly<{ signal: AbortSignal; progress: (completed: number, total: number | null) => void }>, current: () => boolean, adopted?: () => void): Promise<boolean> => {
    const primary = core.sessionRef.current;
    const publication = openedProgramPublicationV1(hostMode, primary === null ? null : { pluginId: primary.pluginId, appId: primary.app.id, instanceId: primary.instanceId }, { pluginId: opened.handle.pluginId, appId: opened.app.id, instanceId: opened.instanceId });
    if (!current() || task.signal.aborted) return false;
    if (publication === "focus-tab") { const focused = focusSpawnedProgram({ pluginId: opened.handle.pluginId, appId: opened.app.id, instanceId: opened.instanceId, label: opened.label, breadcrumb: opened.breadcrumb }); if (focused) adopted?.(); return focused; }
    if (publication === "already-primary") { adopted?.(); return true; }
    if (primary !== null && shellBrowserDocumentsV1(readViteSEnv("VITE_S_BROWSER_STORE"), core.localDataDir)) {
      await runAfterGestureLanesV1(core.scope.rootRef, async () => {});
      await quiesceSessionWorkV1(() => core.sessionWorkRef.current.pending(primary.pluginId, primary.instanceId));
      if (!current() || task.signal.aborted) return false;
    } else if (primary !== null && shellUncommittedEditCountV1(programHistoryProjectionV1(core.historyStore.get(), programHistoryKeyV1(primary), EMPTY_SHELL_HISTORY_PROJECTION_V1).entries) > 0) {
      const identity = core.identityRef.current;
      const checkpoint = { controllerId: primary.app.controllerId, action: "commitCheckpoint", args: { message: "auto", authors: identity ? [{ id: identity.userId, name: identity.displayName }] : [] } };
      const owner = liveChromeTargetV1({ hostMode: core.hostMode, panel: parsePanelState(primary.viewState), loadedPlugins: core.loadedPluginsRef.current, activeWindowIdRef: core.activeWindowIdRef, spawnedIdsRef: core.spawnedIdsRef, contributorInstancesRef: core.contributorInstancesRef, session: primary, action: checkpoint, sealed: core.sealedInstancesRef.current });
      if (owner !== null) await core.onActionRef.current(checkpoint);
      if (!current() || task.signal.aborted) return false;
    }
    let published = false;
    try {
      await core.adoptPreparedPrimarySession(opened.app.id, {
        handle: opened.handle, instanceId: opened.instanceId, current: () => current() && !task.signal.aborted,
        retirement: { signal: task.signal, persist: (owner, signal) => persistProgramDocument(owner, { signal, progress: task.progress }) },
        onPublished: () => { published = true; adopted?.(); },
      });
      if (published) core.dispatch({ type: "SET_ACTIVE_EXAMPLE_ID", value: EMPTY_EXAMPLE_ID });
    } catch (error) {
      if (!published) throw error;
      console.error("[os-shell] opened program post-publication step failed", error);
    }
    return published;
  };
  const publishDocumentTransfers = (): void => {
    documentTransferTasksRef.current = documentTransferTasksV1([...documentTransfersRef.current.values()].map((entry) => entry.transfer));
    for (const listener of [...taskManagerListenersRef.current]) listener();
  };
  const notifyDocumentTransfer = (notice: DocumentTransferNoticeV1, file: string, kind: Severity, { detail, maximumBytes, retry, available }: DocumentTransferDetailV1 = {}): void => {
    const text = documentTransferNoticeTextV1(notice, file, uiLocaleRef.current, maximumBytes);
    showTransientNoticeRef.current(detail ? `${text} ${detail}` : text, kind, documentTransferNoticeCodeV1(notice), retry && { label: localizedLabelTextV1(DOCUMENT_TRANSFER_RETRY_LABEL_V1, uiLocaleRef.current), run: retry, ...(available ? { available } : {}) });
  };
  /** 🪦️ The program `owner` as it stands now: itself, its successor after a guest restart, or `null` while it has none. */
  const successorOf = (handle: PluginWasmHandle, owner: ActiveSession): ActiveSession | null => {
    const instanceId = guestSuccessorsV1.current(handle, owner.instanceId);
    return instanceId === null ? null : instanceId === owner.instanceId ? owner : { ...owner, instanceId };
  };
  /** 🧵️ One file moving into a program as a cancellable Tasks-window task (`documentTransfer` lane): `progress` states
   * `completed` of `total` units (`null` = open-ended), Cancel aborts `signal`, `finish` removes the row. */
  const trackDocumentTransfer = (file: string, pluginId: string, lane: TaskManagerDocumentTransferV1["lane"] = "documentTransfer"): { readonly signal: AbortSignal; readonly cancel: () => void; readonly progress: (completed: number, total: number | null, archiveLoad?: TaskManagerArchiveLoadV1) => void; readonly finish: () => void } => {
    const id = crypto.randomUUID();
    const abort = new AbortController();
    const update = (patch: Partial<TaskManagerDocumentTransferV1>): void => {
      const entry = documentTransfersRef.current.get(id);
      if (entry === undefined) return;
      documentTransfersRef.current.set(id, { ...entry, transfer: { ...entry.transfer, ...patch } });
      publishDocumentTransfers();
    };
    documentTransfersRef.current.set(id, { transfer: { id, file, pluginId, startedAtMs: Date.now(), progress: null, cancelling: false, lane }, abort });
    abort.signal.addEventListener("abort", () => update({ cancelling: true }), { once: true });
    publishDocumentTransfers();
    return {
      signal: abort.signal,
      cancel: () => abort.abort(),
      progress: (completed, total, archiveLoad) => update({
        progress: { completed, total, text: documentTransferProgressTextV1(completed, total, uiLocaleRef.current) },
        ...(archiveLoad ? { archiveLoad } : {}),
      }),
      finish: () => {
        documentTransfersRef.current.delete(id);
        publishDocumentTransfers();
      },
    };
  };
  /** 🎯️ The focused document program, or `null` when the Home or the space host has the canvas. */
  const documentTransferTarget = (): { readonly target: ActiveSession; readonly handle: PluginWasmHandle } | null => {
    const target = resolveSyncTargetSession();
    if (target === null || target.app.id === hostAppId || target.app.id === landingAppId) return null;
    const handle = loadedPlugins.find((entry) => entry.handle.pluginId === target.pluginId)?.handle;
    return handle === undefined ? null : { target, handle };
  };
  /** 📤️ Export Document: the focused program's archive, written as one `.semio-archive` file. */
  const exportDocumentArchive = async (retried?: NonNullable<ReturnType<typeof documentTransferTarget>> & Readonly<{ signal?: AbortSignal }>, limit?: Readonly<{ maximumBytes: number; revision: bigint; current: () => Promise<boolean>; alive: () => boolean }>): Promise<SupersedeSaveV1> => {
    const owned = retried ?? documentTransferTarget();
    if (owned === null) {
      notifyDocumentTransfer("no-document", "", "info");
      return "failed";
    }
    const file = documentArchiveFileNameV1(owned.target.app.id, new Date());
    const task = trackDocumentTransfer(file, owned.target.pluginId, "documentExport");
    const cancel = (): void => task.cancel();
    retried?.signal?.addEventListener("abort", cancel, { once: true });
    if (retried?.signal?.aborted) task.cancel();
    const again: DocumentTransferDetailV1 = {
      available: () => successorOf(owned.handle, owned.target) !== null,
      retry: () => {
        const target = successorOf(owned.handle, owned.target);
        if (target !== null) void exportDocumentArchive({ handle: owned.handle, target });
      },
    };
    try {
      await awaitSnapshotGestureReleaseV1(core.scope.rootRef, task.signal);
      if (limit && (!await limit.current() || !limit.alive())) throw new Error("document-backbone.archive-owner-retired");
      const actor = core.directBrowserActorForSession(owned.target);
      let bytes: Uint8Array;
      let archive: DocumentArchivePack | undefined;
      if (actor === null) {
        if (!owned.handle.readAppDocumentArchive) throw new Error("document-backbone.archive-reader-unavailable");
        archive = await owned.handle.readAppDocumentArchive(owned.target.instanceId, task.signal, task.progress);
        const excess = archiveExcessV1(archive);
        if (excess !== null) {
          tellDocumentTooLargeV1("export", excess, file, uiLocaleRef, showTransientNoticeRef);
          return "too-large";
        }
        bytes = encodeDocumentArchiveBytes(archive);
      } else {
        const { entry, current } = actor;
        if (entry.scope === undefined) throw new Error("document-backbone.archive-owner-unavailable");
        const worker = core.ensureBackboneWorker();
        if (limit === undefined) {
          bytes = await readSignedDocumentArchiveV1(worker, entry.scope, entry.clientInstanceId, current, task.signal, task.progress);
        } else {
          const snapshot = await readSignedDocumentArchiveSnapshotV1(worker, entry.scope, entry.clientInstanceId, current, task.signal, task.progress);
          if (snapshot.revision !== limit.revision) throw new Error("document-backbone.archive-owner-retired");
          bytes = snapshot.bytes;
        }
        if (!current()) throw new Error("document-backbone.archive-owner-retired");
      }
      task.signal.throwIfAborted();
      const excess = encodedArchiveExcessV1(bytes);
      if (excess !== null) {
        tellDocumentTooLargeV1("export", excess, file, uiLocaleRef, showTransientNoticeRef);
        return "too-large";
      }
      const references = await exportByteReferencesV1({
        signal: task.signal,
        whole: () => inspectPortableArchiveV1(owned.handle, owned.target.app, archive ?? decodeDocumentArchiveBytes(bytes), task),
        current: () => knownByteReferencesV1(owned.handle, owned.target.app, owned.target.instanceId, archive ?? decodeDocumentArchiveBytes(bytes), task.signal),
        present: async (reference) => (await archiveByteFileStoreV1().get(reference.root)) !== undefined,
        name: (reference) => reference.root.slice(0, 12),
        tell: (sentence) => showTransientNoticeRef.current(localizedLabelTextV1(sentence, uiLocaleRef.current), "warning", "shell.export-files-missing"),
      });
      const portable = await stageShellPortableArchiveV1(bytes, references, task);
      task.signal.throwIfAborted();
      if (actor !== null ? !actor.current() : !core.loadedPluginsRef.current.some(entry => entry.handle === owned.handle) || successorOf(owned.handle, owned.target)?.instanceId !== owned.target.instanceId) throw new Error("document-backbone.archive-owner-retired");
      if (limit !== undefined && bytes.byteLength > limit.maximumBytes) return "too-large";
      if (limit !== undefined) await deliverSupersedeArchiveV1(limit.current, limit.alive, task.signal, () => downloadMediaExportBlob(file, portable));
      else downloadMediaExportBlob(file, portable);
      notifyDocumentTransfer("exported", file, "info");
      return "saved";
    } catch (error) {
      if (task.signal.aborted) {
        notifyDocumentTransfer("export-cancelled", file, "info", again);
        return "failed";
      }
      console.error(`[os-shell] ${documentTransferNoticeCodeV1("export-failed")} ${owned.target.pluginId}#${owned.target.instanceId}`, error);
      notifyDocumentTransfer(error instanceof PortableArchiveReadbackErrorV1 ? "export-beyond-reader" : documentExportFailureNoticeV1(error), file, "error", again);
      return "failed";
    } finally {
      retried?.signal?.removeEventListener("abort", cancel);
      task.finish();
    }
  };
  supersedeGateV1(core.sessionRef).connect({
    capture: async () => {
      const owned = staticSiteV1() ? documentTransferTarget() : null;
      if (owned === null) return null;
      const effectOwner = core.captureProgramEffectOwner(owned.target);
      const alive = (): boolean => currentOwner(owned.target) && core.isCurrentEffectOwner(effectOwner)
        && core.loadedPluginsRef.current.some(entry => entry.handle === owned.handle)
        && !core.pluginOpInFlightRef.current.has(owned.target.pluginId);
      if (documentLibraryModeV1(core.localDataDir)) {
        const attached = () => [...core.openDocumentSessionsRef.current.values()].find((entry) => entry.plugin === owned.handle && entry.session.instanceId === owned.target.instanceId && entry.persistenceBindings.some((binding) => binding.kind === "browser"));
        return librarySupersedeTargetV1({
          alive,
          stored: () => {
            const entry = attached();
            return entry !== undefined && !entry.persistence.owing && !entry.persistence.stalled && (entry.pendingMutations ?? 0) === 0;
          },
          store: async () => {
            const entry = attached();
            if (entry === undefined) await core.documents.storeShownV1(uiLocaleRef.current);
            else await entry.persistence.published(false);
          },
          wait: (milliseconds) => new Promise((resolve) => setTimeout(resolve, milliseconds)),
          saveFile: async (signal) => (await exportDocumentArchive({ ...owned, signal })) === "saved",
        });
      }
      return captureSupersedeTargetV1({
        name: null,
        instanceId: owned.target.instanceId, alive,
        identity: () => owned.handle.readAppDocumentIdentity(owned.target.instanceId),
        atRisk: async () => {
          const shown = programHistoryProjectionV1(core.historyStore.get(), programHistoryKeyV1(owned.target), EMPTY_SHELL_HISTORY_PROJECTION_V1).editCount;
          return shown !== 0 || (await owned.handle.readHistory(owned.target.instanceId)).editCount !== 0;
        },
        save: (current, alive, revision) => exportDocumentArchive(owned, { maximumBytes: DOCUMENT_ARCHIVE_MAXIMUM_BYTES, current, alive, revision }),
      });
    },
  });
  /** 📥️ Import Document: a picked archive opens as a NEW document of the focused program, loaded with progress and
   * cancellation from the Tasks window; the focused document stays untouched. */
  const importDocumentArchive = async (origin?: NonNullable<ReturnType<typeof documentTransferTarget>>): Promise<void> => {
    const owned = origin ?? documentTransferTarget();
    if (owned === null || session === null) return notifyDocumentTransfer("no-document", "", "info");
    const hostOwner = core.sessionRef.current;
    const effectOwner = origin ? core.captureProgramEffectOwner(owned.target) : null;
    const stillOwned = (): boolean => {
      const target = origin ?? documentTransferTarget(), host = core.sessionRef.current;
      return hostOwner !== null && host?.pluginId === hostOwner.pluginId && host.app.id === hostOwner.app.id && host.instanceId === hostOwner.instanceId && target !== null && target.handle === owned.handle && target.target.pluginId === owned.target.pluginId && target.target.app.id === owned.target.app.id && target.target.instanceId === owned.target.instanceId && core.loadedPluginsRef.current.some(entry => entry.handle === owned.handle) && (effectOwner === null ? currentOwner(owned.target) : core.isCurrentEffectOwner(effectOwner));
    };
    let picked: File | undefined;
    try {
      [picked] = await requestFileSelectionV1(`${DOCUMENT_ARCHIVE_FILE_EXTENSION},${DOCUMENT_ARCHIVE_MEDIA_TYPE}`);
    } catch (error) {
      console.warn(`[os-shell] ${documentTransferNoticeCodeV1("import-failed")} file selection`, error);
      return notifyDocumentTransfer("import-failed", "", "error");
    }
    if (picked === undefined) return;
    if (!stillOwned()) return notifyDocumentTransfer("import-cancelled", picked.name, "info");
    if (!(await supersedeGateV1(core.sessionRef).allow())) return;
    if (!stillOwned()) return notifyDocumentTransfer("import-cancelled", picked.name, "info");
    await importDocumentArchiveFile(picked, undefined, origin);
  };
  /** 📥️ Opens the given archive as a new document of the focused program. */
  const importDocumentArchiveFile = async (picked: File, accepted?: () => void, origin?: NonNullable<ReturnType<typeof documentTransferTarget>>): Promise<boolean> => {
    const owned = origin ?? documentTransferTarget();
    if (owned === null || session === null) {
      notifyDocumentTransfer("no-document", "", "info");
      return false;
    }
    const effectOwner = origin ? core.captureProgramEffectOwner(owned.target) : null;
    const ownerCurrent = (): boolean => core.loadedPluginsRef.current.some(entry => entry.handle === owned.handle) && (effectOwner === null ? currentOwner(owned.target) : core.isCurrentEffectOwner(effectOwner));
    if (!ownerCurrent()) return false;
    if (!beginDocumentTransferV1(transferInFlightRef)) {
      notifyDocumentTransfer("transfer-busy", picked.name, "info");
      return false;
    }
    try {
      return await importDocumentArchiveOnce(owned, session, picked, accepted, origin !== undefined);
    } finally {
      transferInFlightRef.current = false;
    }
  };
  const importDocumentArchiveOnce = async (owned: NonNullable<ReturnType<typeof documentTransferTarget>>, hostOwner: ActiveSession, picked: File, accepted?: () => void, explicit = false): Promise<boolean> => {
    const effectOwner = explicit ? core.captureProgramEffectOwner(owned.target) : null;
    const ownerCurrent = (): boolean => effectOwner === null ? currentOwner(owned.target) : core.isCurrentEffectOwner(effectOwner);
    const current = (): boolean => {
      const host = core.sessionRef.current;
      return ownerCurrent() && host?.pluginId === hostOwner.pluginId && host.app.id === hostOwner.app.id && host.instanceId === hostOwner.instanceId && core.loadedPluginsRef.current.some(entry => entry.handle === owned.handle) && !core.pluginOpInFlightRef.current.has(owned.handle.pluginId);
    };
    const copy = owned.handle.copyAppDocumentArchive;
    const task = trackDocumentTransfer(picked.name, owned.target.pluginId);
    let instanceId: number | null = null;
    let published = false;
    let releaseByteFiles: (() => Promise<void>) | undefined;
    try {
      if (!current()) throw new Error("archive-file.owner-retired");
      if (!copy) throw new Error("document-backbone.archive-copy-unavailable");
      let archive: DocumentArchivePack;
      let portable: Awaited<ReturnType<typeof openPortableArchiveBlobV1>>;
      try {
        portable = await openPortableArchiveBlobV1(picked, task);
        task.signal.throwIfAborted();
        archive = decodeDocumentArchiveBytes(portable.archive);
      } catch (error) {
        task.signal.throwIfAborted();
        console.warn(`[os-shell] ${documentTransferNoticeCodeV1("import-unreadable")} ${picked.name}`, error);
        notifyDocumentTransfer("import-unreadable", picked.name, "warning");
        return false;
      }
      if (!current()) throw new Error("archive-file.owner-retired");
      const excess = archiveExcessV1(archive);
      if (excess !== null) {
        tellDocumentTooLargeV1("import", excess, picked.name, uiLocaleRef, showTransientNoticeRef);
        return false;
      }
      const references = await inspectArchiveByteReferencesV1(owned.handle, owned.target.app, archive, { signal: task.signal, progress: (completed, total) => task.progress(completed, total) });
      if (!current() || task.signal.aborted) throw task.signal.reason ?? new Error("archive-file.owner-retired");
      instanceId = await owned.handle.createApp(owned.target.app.id);
      if (!current() || task.signal.aborted) throw task.signal.reason ?? new Error("archive-file.owner-retired");
      const archiveInstanceId = instanceId;
      await copy(archiveInstanceId, archive, task.signal, (status) => task.progress(status.completed, status.total > 0 ? status.total : null, { instanceId: archiveInstanceId, operation: status.operation, state: status.state }));
      if (!current() || task.signal.aborted) throw task.signal.reason ?? new Error("archive-file.owner-retired");
      const byteStore = archiveByteFileStoreV1();
      const restored = await restoreArchiveByteFilesV1(byteStore, `byte-file:${crypto.randomUUID()}`, task.signal, store =>
        portable.restore(archiveByteFileRootsV1(references), BYTE_CONTENT_TREE, store, task.signal, progress => task.progress(progress.bytes, null)));
      releaseByteFiles = restored.release;
      if (!current() || task.signal.aborted) throw task.signal.reason ?? new Error("archive-file.owner-retired");
      const program = spacePrograms.find((entry) => entry.pluginId === owned.target.pluginId && entry.appId === owned.target.app.id);
      const shownInstanceId = instanceId;
      const publish = async (): Promise<boolean> => {
        published = await publishOpenedProgram({ handle: owned.handle, app: owned.target.app, instanceId: shownInstanceId, label: program?.label, breadcrumb: program?.breadcrumb }, task, current);
        if (!published) throw task.signal.reason ?? new Error("import.publication-unavailable");
        accepted?.();
        return true;
      };
      if (shellBrowserDocumentsV1(readViteSEnv("VITE_S_BROWSER_STORE"), core.localDataDir)) {
        const key = await keepRestoredArchiveFilesV1(restored, task.signal, source =>
          core.documents.keepImportedProgramV1(owned.handle, owned.target.app, shownInstanceId, importedDocumentNameV1(picked.name), task.signal, source, publish));
        if (key === null) {
          console.warn(`[os-shell] ${documentTransferNoticeCodeV1("import-original-not-kept")} ${picked.name}: no browser library entry was made`);
          notifyDocumentTransfer("import-original-not-kept", picked.name, "warning");
          return true;
        }
      } else await publish();
      notifyDocumentTransfer("imported", picked.name, "info");
      return true;
    } catch (error) {
      if (published) {
        console.warn(`[os-shell] ${documentTransferNoticeCodeV1("import-original-not-kept")} ${picked.name}`, error);
        notifyDocumentTransfer("import-original-not-kept", picked.name, "warning");
        return true;
      }
      const notice: DocumentTransferNoticeV1 = task.signal.aborted ? "import-cancelled" : "import-failed";
      if (!documentLoadCancelledV1(error, task.signal)) console.warn(`[os-shell] ${documentTransferNoticeCodeV1(notice)} ${picked.name}`, error);
      const successors = (): Readonly<{ target: ActiveSession; host: ActiveSession }> | null => {
        const hostHandle = core.loadedPluginsRef.current.find((entry) => entry.handle.pluginId === hostOwner.pluginId)?.handle;
        const target = successorOf(owned.handle, owned.target), host = hostHandle === undefined ? null : successorOf(hostHandle, hostOwner);
        return target === null || host === null || (explicit ? !core.isCurrentEffectOwner(core.captureProgramEffectOwner(target)) : !currentOwner(target)) ? null : { target, host };
      };
      notifyDocumentTransfer(notice, picked.name, task.signal.aborted ? "info" : "error", { available: () => successors() !== null, retry: () => {
        const now = successors();
        if (now === null) return;
        if (!beginDocumentTransferV1(transferInFlightRef)) return notifyDocumentTransfer("transfer-busy", picked.name, "info");
        void importDocumentArchiveOnce({ handle: owned.handle, target: now.target }, now.host, picked, accepted, explicit).finally(() => { transferInFlightRef.current = false; });
      } });
      if (instanceId !== null && !published) await owned.handle.destroyApp(instanceId).catch((destroyError: unknown) => console.error(`[os-shell] imported instance ${instanceId} could not be closed`, destroyError));
      return false;
    } finally {
      if (!published && releaseByteFiles) await releaseByteFiles().catch(error => console.error("[os-shell] imported archive byte files could not be released", error));
      task.finish();
    }
  };
  const keepFolderDocument = async (owner: Readonly<{ handle: PluginWasmHandle; app: AppDefinition }>, instanceId: number, name: string, task: Readonly<{ signal: AbortSignal; progress: (completed: number, total: number | null) => void }>, hostSession: ActiveSession | null, held: () => boolean, publish: (current: () => boolean) => boolean | Promise<boolean>): Promise<boolean> => {
    if (folderStoreRefusedV1(documentLibraryModeV1(core.localDataDir), "keepFolderDocument")) throw new Error("folder-store.refused");
    const current = (): boolean => {
      const host = core.sessionRef.current;
      return held() && hostSession !== null && host?.pluginId === hostSession.pluginId && host?.app.id === hostSession.app.id && host?.instanceId === hostSession.instanceId && core.loadedPluginsRef.current.some((entry) => entry.handle === owner.handle);
    };
    const schema = owner.app.io?.artifactSchema;
    if (!schema || !owner.handle.readAppDocumentArchive || !current()) throw new Error("natural-file.persistence-owner-unavailable");
    let documentId: string | null = null;
    const autosave = autosaveReleaseV1<OpenDocumentSession>({
      open: () => {
        const open = documentId === null ? undefined : core.openDocumentSessionsRef.current.get(documentId);
        return open !== undefined && open.plugin === owner.handle && open.scope === undefined ? open : undefined;
      },
      key: (open) => open.documentId,
      hold: (open, archive) => { open.heldArchive = archive; },
      released: releasedDocumentsV1,
      close: async (open) => { core.closeDocumentRef.current(open.documentId, open.clientInstanceId); await core.documentAttachmentLane(owner.handle, instanceId).drain(); },
      reopen: (open) => core.openDocumentRef.current(open.openingReference, open.persistenceBindings, { plugin: owner.handle, session: open.session, programHoldsDocument: true }),
    });
    return keepArtifactOpeningV1({
      name, schema, surface: { pluginId: owner.handle.pluginId, appId: owner.app.id }, dataDir: core.localDataDir, nowMs: Date.now(),
      signal: task.signal, current, progress: task.progress,
      identity: async () => { const identity = await owner.handle.readAppDocumentIdentity(instanceId); documentId = identity.parent_document_id; return identity; },
      archive: async () => {
        const before = await owner.handle.readAppDocumentIdentity(instanceId);
        if (before.parent_document_id !== documentId) throw new Error("natural-file.archive-owner-changed");
        const archive = await owner.handle.readAppDocumentArchive!(instanceId, task.signal, task.progress);
        const after = await owner.handle.readAppDocumentIdentity(instanceId);
        if (after.parent_document_id !== documentId) throw new Error("natural-file.archive-owner-changed");
        return archive;
      },
      write: async (admission) => {
        if (core.localCatalogRef.current.documents.some((entry) => entry.documentId === admission.document.documentId)) throw new Error("natural-file.document-already-kept");
        await autosave.release(admission.archive);
        return core.writeLocalDocumentRef.current({ ...admission, references: await archiveByteFileLinesV1(owner.handle, owner.app, instanceId, decodeDocumentArchiveBytes(admission.archive), task.signal) });
      },
      attach: (admission) => core.openDocumentRef.current({ documentId: admission.document.documentId, schema }, [admission.binding], { plugin: owner.handle, programHoldsDocument: true, session: { pluginId: owner.handle.pluginId, app: owner.app, instanceId, viewState: spawnedProgramViewStateV1(hostSession!.viewState, owner.app) } }),
      record: async (document) => (await core.recordLocalCatalogRef.current(admitLocalDocument(document))) !== null,
      publish: () => publish(current),
      close: async (receipt) => { core.closeDocumentRef.current(receipt.runtimeKey, receipt.clientInstanceId); await core.documentAttachmentLane(owner.handle, instanceId).drain(); },
      unlist: async (document) => { if ((await core.recordLocalCatalogRef.current(retireLocalDocument(document.documentId))) === null) throw new Error("natural-file.catalog-retirement-failed"); },
      report: (error) => console.error("[os-shell] imported document retirement failed", error),
    }).then((kept) => {
      autosave.commit();
      return kept;
    }, async (error: unknown) => {
      await autosave.restore();
      throw error;
    });
  };
  const keepProgramDocument = async (...request: Parameters<typeof keepFolderDocument>) => {
    const [owner, instanceId, name, task, hostSession, held, publish] = request;
    const current = (): boolean => {
      const host = core.sessionRef.current;
      return held() && hostSession !== null && host?.pluginId === hostSession.pluginId && host?.app.id === hostSession.app.id && host?.instanceId === hostSession.instanceId && core.loadedPluginsRef.current.some((entry) => entry.handle === owner.handle);
    };
    return keepShownProgramV1({
      library: shellBrowserDocumentsV1(readViteSEnv("VITE_S_BROWSER_STORE"), core.localDataDir),
      held: () => [...core.openDocumentSessionsRef.current.values()].some((open) => open.plugin === owner.handle && open.session.instanceId === instanceId && open.persistenceBindings.some((binding) => binding.kind === "browser")),
      keepInLibrary: (shown) => core.documents.keepImportedProgramV1(owner.handle, owner.app, instanceId, name === "" ? "" : importedDocumentNameV1(name), task.signal, undefined, shown),
      keepInFolder: () => keepFolderDocument(...request),
      publish: async () => publish(current),
      unattached: (error, retry) => {
        void core.documents.storeShownV1(uiLocaleRef.current);
        console.warn(`[os-shell] ${documentTransferNoticeCodeV1("import-original-not-kept")} ${name}`, error);
        notifyDocumentTransfer("import-original-not-kept", name, "warning", { available: () => { const shown = core.sessionRef.current; return (hostMode && current()) || (held() && shown?.pluginId === owner.handle.pluginId && shown.app.id === owner.app.id && shown.instanceId === instanceId && core.loadedPluginsRef.current.some((entry) => entry.handle === owner.handle)); }, retry });
      },
    });
  };
  const keepOrReattachProgramDocument = async (owner: Readonly<{ handle: PluginWasmHandle; app: AppDefinition }>, instanceId: number, name: string, task: Readonly<{ signal: AbortSignal; progress: (completed: number, total: number | null) => void }>, hostOwner: ActiveSession | null, held: () => boolean): Promise<void> => {
    const current = (): boolean => {
      const host = core.sessionRef.current;
      return !task.signal.aborted && held() && hostOwner !== null && host?.pluginId === hostOwner.pluginId && host.app.id === hostOwner.app.id && host.instanceId === hostOwner.instanceId && core.loadedPluginsRef.current.some(entry => entry.handle === owner.handle);
    };
    const identity = await owner.handle.readAppDocumentIdentity(instanceId);
    if (!current()) throw task.signal.reason ?? new Error("natural-file.persistence-owner-unavailable");
    const kept = folderListedDocumentV1(documentLibraryModeV1(core.localDataDir), core.localCatalogRef.current.documents, identity.parent_document_id);
    if (kept === undefined) { await keepProgramDocument(owner, instanceId, name, task, hostOwner, held, () => true); return; }
    if (kept.surface?.pluginId !== owner.handle.pluginId || kept.surface.appId !== owner.app.id || kept.schema !== owner.app.io?.artifactSchema || !owner.handle.readAppDocumentArchive) throw new Error("natural-file.kept-owner-mismatch");
    const stillKept = (): boolean => {
      const live = core.localCatalogRef.current.documents.find(entry => entry.documentId === kept.documentId);
      return current() && live?.schema === kept.schema && live.target === kept.target && live.admittedAtMs === kept.admittedAtMs && live.surface?.pluginId === kept.surface?.pluginId && live.surface?.appId === kept.surface?.appId;
    };
    await core.documentAttachmentLane(owner.handle, instanceId).drain();
    if (!stillKept()) throw task.signal.reason ?? new Error("natural-file.persistence-owner-unavailable");
    const snapshot = await owner.handle.readAppDocumentArchive(instanceId, task.signal, task.progress);
    const after = await owner.handle.readAppDocumentIdentity(instanceId);
    if (!stillKept() || after.parent_document_id !== kept.documentId) throw new Error("natural-file.archive-owner-changed");
    const excess = archiveExcessV1(snapshot);
    if (excess !== null) {
      tellDocumentTooLargeV1("kept", excess, kept.name || name, uiLocaleRef, showTransientNoticeRef);
      throw new Error("natural-file.document-too-large");
    }
    const archive = encodeDocumentArchiveBytes(snapshot);
    const references = await archiveByteFileLinesV1(owner.handle, owner.app, instanceId, snapshot, task.signal);
    if (!await core.writeLocalDocumentRef.current({ document: kept, archive, references, binding: localCatalogBindingV1(kept) })) throw new Error("natural-file.archive-not-persisted");
    if (!stillKept()) throw task.signal.reason ?? new Error("natural-file.persistence-owner-unavailable");
    const fresh = await owner.handle.readAppDocumentArchive(instanceId, task.signal);
    if (!await sameOwnedArchiveV1(fresh, snapshot, task.signal) || !stillKept()) throw new Error("natural-file.saved-revision-changed");
    const receipt = await core.openDocumentRef.current({ documentId: kept.documentId, schema: kept.schema }, [localCatalogBindingV1(kept)], { plugin: owner.handle, session: { pluginId: owner.handle.pluginId, app: owner.app, instanceId, viewState: spawnedProgramViewStateV1(hostOwner!.viewState, owner.app) } });
    if (receipt === null) throw new Error("natural-file.attachment-refused");
    if (!stillKept()) {
      core.closeDocumentRef.current(receipt.runtimeKey, receipt.clientInstanceId);
      await core.documentAttachmentLane(owner.handle, instanceId).drain();
      throw task.signal.reason ?? new Error("natural-file.persistence-owner-unavailable");
    }
  };
  const settleBrowserWrite = async (entry: OpenDocumentSession, owner: () => boolean, signal: AbortSignal): Promise<void> => {
    if (!entry.persistence.writable) throw new Error("natural-file.archive-not-persisted");
    let finished = false, failed = false, failure: unknown, previousFailure = entry.status?.writeFailure?.code;
    void entry.persistence.published(false).then(() => { finished = true; }, (error: unknown) => { failure = error; failed = true; finished = true; });
    const deadline = Date.now() + LOCAL_CATALOG_WRITE_DEADLINE_MS_V1;
    for (;;) {
      if (signal.aborted || !owner() || !entry.persistence.writable) throw signal.reason ?? new Error("natural-file.persistence-owner-unavailable");
      if (failed) throw failure;
      const writeFailure = entry.status?.writeFailure?.code;
      if (writeFailure === undefined) previousFailure = undefined;
      else if (writeFailure !== previousFailure) throw new Error("natural-file.archive-not-persisted");
      if (writeFailure === undefined && finished && !entry.persistence.owing && !entry.persistence.stalled && (entry.pendingMutations ?? 0) === 0) return;
      if (Date.now() >= deadline) throw new Error("natural-file.archive-not-persisted");
      await new Promise<void>((resolve) => setTimeout(resolve, 50));
    }
  };
  /** 💾️ Writes the attached document and waits for the exact read-back. One too large to open again is not written over its last saved state; `kept` says which. */
  const persistAttachedProgramDocument = async (owned: { readonly handle: PluginWasmHandle; readonly target: ActiveSession; readonly verifyExisting?: boolean }, signal: AbortSignal, current: () => boolean = () => true, inspectCurrent: () => Record<string, boolean> = () => ({})) => {
    const entries = [...core.openDocumentSessionsRef.current.entries()].filter(([, entry]) => entry.plugin === owned.handle && entry.session.instanceId === owned.target.instanceId && entry.session.app.id === owned.target.app.id);
      if (entries.length !== 1) throw new Error("natural-file.archive-owner-ambiguous");
      const [runtimeKey, entry] = entries[0]!;
      const browser = entry.persistenceBindings.find((binding) => binding.kind === "browser");
      const worker = core.ensureBackboneWorker();
      const heldArchive = (): boolean => {
        const callerCurrent = current(), entryCurrent = core.openDocumentSessionsRef.current.get(runtimeKey) === entry, workerCurrent = core.backboneWorkerRef.current === worker, pluginCurrent = core.loadedPluginsRef.current.some((candidate) => candidate.handle === owned.handle);
        const held = callerCurrent && entryCurrent && workerCurrent && pluginCurrent && (browser === undefined || (entry.persistenceBindings.includes(browser) && !core.documents.browserWriteGoneV1(browser)));
        if (!held) try {
          if (globalThis.localStorage?.getItem("SEMIO_RUNTIME_DIAGNOSTICS_MEDIA_EXPORT") === "1") {
            const name = "semio.natural-file.owner";
            if (performance.getEntriesByName(name, "mark").length >= 128) performance.clearMarks(name);
            performance.mark(name, { detail: { callerCurrent, entryCurrent, workerCurrent, pluginCurrent, signalAborted: signal.aborted, ...inspectCurrent() } });
          }
        } catch {}
        return held;
      };
      const before = await readOwnedDocumentArchiveV1(owned.handle, entry, runtimeKey, core.openDocumentSessionsRef.current, heldArchive, signal, owned.verifyExisting === true);
      if (before === null || !heldArchive() || signal.aborted) throw signal.reason ?? new Error("natural-file.archive-owner-retired");
      if (archiveExcessV1(before) !== null) return { runtimeKey, entry, archive: before, heldArchive, kept: false as const };
      if (browser !== undefined) await settleBrowserWrite(entry, heldArchive, signal);
      const archive = browser === undefined ? before : await readOwnedDocumentArchiveV1(owned.handle, entry, runtimeKey, core.openDocumentSessionsRef.current, heldArchive, signal, owned.verifyExisting === true);
      if (archive === null || !heldArchive() || signal.aborted) throw signal.reason ?? new Error("natural-file.archive-owner-retired");
      if (archiveExcessV1(archive) !== null) return { runtimeKey, entry, archive, heldArchive, kept: false as const };
      if (browser !== undefined) {
        const expected = encodeDocumentArchiveBytes(archive);
        if (entry.heldArchive === undefined || !sameLocalDocumentArchiveV1(entry.heldArchive, expected)) throw new Error("natural-file.saved-revision-changed");
        return { runtimeKey, entry, expected, heldArchive, kept: true as const };
      }
      const expected = encodeDocumentArchiveBytes(archive), references = await archiveByteFileLinesV1(owned.handle, entry.session.app, entry.session.instanceId, archive, signal);
      const readFolder = async (readSignal = signal): Promise<Uint8Array | null> => {
        const folder = entry.persistenceBindings.find((binding) => binding.kind === "folder" && binding.dataClass === "persistedLocalOnly");
        if (folder === undefined || folder.kind !== "folder") return null;
        if (isBrowserFolderPathV1(folder.path)) return (await sharedBrowserFolderV1().read(browserDocumentKeyV1(folder.path, entry.documentId))) ?? null;
        const response = await fetch(`${FOLDER_ENDPOINT_PATH}?uri=${encodeURIComponent(`folder://${folder.path}`)}&documentId=${encodeURIComponent(entry.documentId)}`, { cache: "no-store", signal: readSignal });
        if (!response.ok || response.status === 204) return null;
        return new Uint8Array(await response.arrayBuffer());
      };
      if (owned.verifyExisting && heldArchive() && !signal.aborted) {
        const probeSignal = AbortSignal.any([signal, AbortSignal.timeout(1000)]);
        const existing = await new Promise<Uint8Array | null>(resolve => {
          const finish = (value: Uint8Array | null): void => {probeSignal.removeEventListener("abort", cancel); resolve(value);};
          const cancel = () => finish(null);
          probeSignal.addEventListener("abort", cancel, {once: true});
          if (probeSignal.aborted) cancel();
          else void readFolder(probeSignal).then(finish, cancel);
        });
        if (existing !== null && heldArchive() && !signal.aborted && sameLocalDocumentArchiveV1(existing, expected)) return { runtimeKey, entry, expected, heldArchive, kept: true as const };
      }
      if (!entry.persistence.writable) throw new Error("natural-file.archive-not-persisted");
      const readback = await awaitVerifiedReadbackV1<Uint8Array>({
        signal: signal, timeoutMs: LOCAL_CATALOG_WRITE_DEADLINE_MS_V1,
        current: heldArchive,
        accepts: (bytes) => sameLocalDocumentArchiveV1(bytes, expected),
        subscribe: (listener) => {
          if (core.localDocumentOwnersRef.current.has(entry.clientInstanceId)) throw new Error("natural-file.save-owner-busy");
          const observer = { status: listener.status, archive: listener.archive };
          core.localDocumentOwnersRef.current.set(entry.clientInstanceId, observer);
          return () => { if (core.localDocumentOwnersRef.current.get(entry.clientInstanceId) === observer) core.localDocumentOwnersRef.current.delete(entry.clientInstanceId); };
        },
        submit: () => { entry.persistence.posted(expected); const wire = encodeBackboneWorkerRequest({ kind: "send", documentId: entry.documentId, clientInstanceId: entry.clientInstanceId, ...(entry.scope === undefined ? {} : { spaceId: entry.scope.spaceId }), message: { kind: "localDocumentArchive", archive: expected, references } }); worker.postMessage({ wire }, [wire.buffer]); },
        read: readFolder,
        probe: () => worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "send", documentId: entry.documentId, clientInstanceId: entry.clientInstanceId, ...(entry.scope === undefined ? {} : { spaceId: entry.scope.spaceId }), message: { kind: "externalChanged" } }) }),
      });
      if (readback === null) throw signal.reason ?? new Error("natural-file.archive-not-persisted");
    return { runtimeKey, entry, expected, heldArchive, kept: true as const };
  };
  /** 🪟️ Whether the session or one of its spawned programs still shows `program`. */
  const programShown = (program: ActiveSession): boolean => {
    const host = core.sessionRef.current;
    return host !== null && ((host.pluginId === program.pluginId && host.instanceId === program.instanceId && host.app.id === program.app.id) || parsePanelState(host.viewState)?.spawnedApps.some(entry => entry.pluginId === program.pluginId && entry.appId === program.app.id && entry.instanceId === program.instanceId) === true);
  };
  const persistProgramDocument = async (owner: ProgramRetirementOwnerV1, task: Pick<ReturnType<typeof trackDocumentTransfer>, "signal" | "progress">): Promise<void> => {
    const held = (): boolean => core.loadedPluginsRef.current.some(entry => entry.handle === owner.handle) && programShown(owner.session);
    if (task.signal.aborted || !held()) throw task.signal.reason ?? new Error("program-retirement.owner-stale");
    if (isViewOnlyV1(owner.handle, owner.session.instanceId) || programContentAbandonedV1(owner.handle, owner.session.instanceId)) return;
    const entries = [...core.openDocumentSessionsRef.current.values()].filter(entry => entry.plugin === owner.handle && entry.session.instanceId === owner.session.instanceId && entry.session.app.id === owner.session.app.id);
    if (entries.length === 0) {
      const identity = await owner.handle.readAppDocumentIdentity(owner.session.instanceId);
      if (task.signal.aborted || !held()) throw task.signal.reason ?? new Error("program-retirement.owner-stale");
      const touched = owner.session.documentInitialized === true || Object.values(programHistoryProjectionV1(core.historyStore.get(), programHistoryKeyV1(owner.session), EMPTY_SHELL_HISTORY_PROJECTION_V1).entries).some(entry => entry.kind === "mutation" && entry.applied !== false);
      if (!programRetirementKeepsDocumentV1(core.localDataDir, identity.parent_document_id, touched)) return;
      await keepOrReattachProgramDocument({ handle: owner.handle, app: owner.session.app }, owner.session.instanceId, owner.name === owner.session.app.id ? "" : freeDocumentNameV1(owner.name, core.localCatalogRef.current.documents), task, core.sessionRef.current, held);
      await core.documentAttachmentLane(owner.handle, owner.session.instanceId).drain();
      if (task.signal.aborted || !held()) throw task.signal.reason ?? new Error("program-retirement.owner-stale");
    } else {
      for (const patient = Date.now() + 8_000; entries.some(entry => entry.persistence.awaiting) && Date.now() < patient && !task.signal.aborted;) await new Promise(resolve => setTimeout(resolve, 50));
      if (retirementSkipPersistenceV1(entries, core.documents.browserWriteGoneV1)) return;
      const { runtimeKey, entry, expected, heldArchive, kept } = await persistAttachedProgramDocument({ handle: owner.handle, target: owner.session }, task.signal, held);
      if (!kept) throw new Error("program-retirement.document-too-large");
      const archive = await readOwnedDocumentArchiveV1(owner.handle, entry, runtimeKey, core.openDocumentSessionsRef.current, () => held() && heldArchive(), task.signal);
      if (task.signal.aborted || !held() || !heldArchive() || archive === null || !sameLocalDocumentArchiveV1(encodeDocumentArchiveBytes(archive), expected)) throw task.signal.reason ?? new Error("program-retirement.saved-revision-changed");
      const dataDir = core.localDataDir, schema = owner.session.app.io?.artifactSchema;
      if (dataDir && schema) {
        const surface = { pluginId: owner.session.pluginId, appId: owner.session.app.id };
        const documents = core.localCatalogRef.current.documents;
        const document = retiredBrowserAutosaveCatalogEntryV1(documents, {
          documentId: entry.documentId,
          schema,
          name: owner.name === owner.session.app.id ? "" : freeDocumentNameV1(owner.name, documents),
          surface,
          target: localFolderAutosavePathV1(dataDir, surface),
          admittedAtMs: Date.now(),
        }, entry.persistenceBindings);
        if (document !== null && (await core.recordLocalCatalogRef.current(admitLocalDocument(document))) === null) throw new Error("program-retirement.catalog-record-refused");
      }
    }
  };
  core.persistProgramDocumentRef.current = async (owner, signal, proof): Promise<void> => {
    if (!beginDocumentTransferV1(transferInFlightRef)) throw new Error("program-retirement.transfer-busy");
    const task = trackDocumentTransfer(owner.name, owner.handle.pluginId), cancel = (): void => task.cancel();
    signal.addEventListener("abort", cancel, { once: true });
    if (signal.aborted) cancel();
    try {
      if (proof === undefined) {
        await persistProgramDocument(owner, task);
        return;
      }
      const { runtimeKey, clientInstanceId, current } = proof;
      const entry = core.openDocumentSessionsRef.current.get(runtimeKey);
      if (!current() || entry?.clientInstanceId !== clientInstanceId || entry.plugin !== owner.handle || entry.session.instanceId !== owner.session.instanceId) throw new Error("program-retirement.owner-stale");
      const archive = await persistAttachedProgramDocument({ handle: owner.handle, target: owner.session, verifyExisting: true }, task.signal, current);
      if (archive.runtimeKey !== runtimeKey || archive.entry !== entry || !archive.heldArchive()) throw new Error("program-retirement.owner-stale");
      if (!archive.kept) throw new Error("program-retirement.document-too-large");
    } finally {
      signal.removeEventListener("abort", cancel);
      task.finish();
      transferInFlightRef.current = false;
    }
  };
  /** 📤️ Downloads one declared output from the exact app and saved revision captured by the input funnel. */
  const exportMediaFile = async (target: ActiveSession, current: () => boolean, actionId: MediaFileExportActionIdV1, selection?: MediaFileExportOperationV1["selection"], args?: unknown): Promise<void> => {
    if ((actionId === "exportPlaybackFile" || actionId === "keepPlaybackArtifact") && selection === undefined) throw new Error("media-export.selection-mismatch");
    const variant = actionId === "exportPlaybackFile" || actionId === "keepPlaybackArtifact" ? 0 : selectedMediaFileVariantV1(target.app, actionId, args);
    if (variant === null) throw new Error("media-export.variant-invalid");
    const declaration = declaredMediaFileExportV1(target.app, actionId);
    const handle = core.loadedPluginsRef.current.find(entry => entry.handle.pluginId === target.pluginId)?.handle;
    const file = declaration?.filename ?? "";
    if (declaration === null || handle === undefined) throw new Error("media-export.declaration-unavailable");
    if (!beginDocumentTransferV1(transferInFlightRef)) return notifyDocumentTransfer("transfer-busy", file, "info");
    const task = trackDocumentTransfer(file, target.pluginId, "documentExport");
    const again: DocumentTransferDetailV1 = {
      available: () => successorOf(handle, target) !== null,
      retry: () => {
        const successor = successorOf(handle, target);
        if (successor !== null) void exportMediaFile(successor, successor === target ? current : () => successorOf(handle, successor) === successor && programShown(successor), actionId, selection, args);
      },
    };
    const held = (): boolean => current() && core.loadedPluginsRef.current.some(entry => entry.handle === handle) && !core.pluginOpInFlightRef.current.has(handle.pluginId);
    try {
      await awaitSnapshotGestureReleaseV1(core.scope.rootRef, task.signal);
      const keeping = actionId === "keepPlaybackArtifact";
      if (keeping && !documentLibraryModeV1(core.localDataDir) && !canKeepGeneratedFolderArtifactV1(core.localDataDir)) throw new Error("media-export.catalog-unavailable");
      const admission: { outcome?: "published" | "pending" } = {};
      const verifySource = async () => {
        task.signal.throwIfAborted();
        if (!held() || selection === undefined) throw new Error("media-export.source-changed");
        const identity = await handle.readAppDocumentIdentity(target.instanceId);
        task.signal.throwIfAborted();
        if (!held() || identity.app_instance_id !== target.instanceId || identity.parent_document_id !== selection.parentDocumentId || String(identity.base_revision) !== selection.revision) throw new Error("media-export.source-changed");
      };
      const sinkFactory = keeping ? async (name: string, mime: string) => {
        const pages = createBlobPageAccumulator();
        return {
          write: async (chunk: Uint8Array) => pages.write(chunk),
          abort: async () => pages.discard(),
          close: async () => {
            await verifySource();
            const blob = pages.finish(mime);
            await openNaturalFile(new File([blob], name, { type: mime }), null, undefined, { task, verifySource, declaration, sourceDocumentId: selection!.parentDocumentId, completed: outcome => { admission.outcome = outcome; } });
            if (admission.outcome === undefined) throw new Error("media-export.catalog-admission-failed");
          },
        };
      } : shellSegmentedDownloadSinkFactory;
      if (await downloadDeclaredMediaFileV1({ instanceId: target.instanceId, declaration, port: handle, signal: task.signal, current: held, progress: task.progress, sinkFactory, variant, ...(selection === undefined ? {} : { selection }) })) notifyDocumentTransfer(admission.outcome === "pending" ? "artifact-publication-pending" : keeping ? "artifact-kept" : "exported", file, "info");
      else if (task.signal.aborted) notifyDocumentTransfer("export-cancelled", file, "info", again);
      else notifyDocumentTransfer("export-failed", file, "error", again);
    } catch (error) {
      if (task.signal.aborted) return notifyDocumentTransfer("export-cancelled", file, "info", again);
      console.error(`[os-shell] ${documentTransferNoticeCodeV1("export-failed")} ${target.pluginId}#${target.instanceId}`, error);
      notifyDocumentTransfer(documentExportFailureNoticeV1(error), file, "error", again);
    } finally {
      task.finish();
      transferInFlightRef.current = false;
    }
  };
  const saveNaturalFile = async (origin?: NonNullable<ReturnType<typeof documentTransferTarget>>, transportId?: string): Promise<void> => {
    const owned = origin ?? documentTransferTarget();
    if (owned === null) return notifyDocumentTransfer("no-document", "", "info");
    const { handle, target } = owned;
    const saveBlock = (): DocumentTransferNoticeV1 | undefined => {
      if (!core.loadedPluginsRef.current.some(entry => entry.handle === handle)
        || core.sealedInstancesRef.current.sealed(handle, target.pluginId, target.instanceId)
        || core.pluginOpInFlightRef.current.has(target.pluginId)) return "file-save-cancelled";
      if (programTimeTravelActiveV1(core.historyStore.get(), target)) return "file-save-history-active";
    };
    const format = naturalFileFormatV1(owned.target.app);
    const exportMedia = owned.handle.exportAppMedia;
    const keptName = core.localCatalogRef.current.documents.find((document) => [...core.openDocumentSessionsRef.current.values()].some((entry) => entry.plugin === owned.handle && entry.session.instanceId === owned.target.instanceId && entry.session.app.id === owned.target.app.id && entry.documentId === document.documentId))?.name;
    const converts = format !== null && naturalFileConvertsV1(owned.target.app, format);
    const rawFile = format === null ? "" : naturalFileSaveNameV1(keptName, owned.target.app.id, format.extension, new Date(), converts);
    let file = rawFile;
    const transports = format === null || transportId === undefined ? [] : core.hostPorts?.formatCatalog?.naturalExportTransportsOf?.(format)?.filter(entry => entry.id === transportId) ?? [];
    const selectedTransport = transports.length === 1 ? transports[0] : undefined;
    const blocked = saveBlock();
    if (blocked !== undefined) return notifyDocumentTransfer(blocked, file, "info");
    const declaration = format === null ? null : declaredNaturalMediaFileExportV1(owned.target.app, format, rawFile);
    if (!beginDocumentTransferV1(transferInFlightRef)) return notifyDocumentTransfer("transfer-busy", file, "info");
    const task = trackDocumentTransfer(file, owned.target.pluginId, "documentExport");
    try {
      if (format === null || (declaration === null && exportMedia === undefined)) throw new Error("natural-file.exporter-unavailable");
      if (transportId !== undefined && (selectedTransport === undefined || declaration === null)) throw new Error("natural-file.export-transport-unavailable");
      const delivery = selectedTransport?.prepare(rawFile, task.signal);
      if (delivery !== undefined) file = delivery.filename;
      await awaitSnapshotGestureReleaseV1(core.scope.rootRef, task.signal);
      task.progress(0, 1);
      const sessions = () => [...core.openDocumentSessionsRef.current.entries()].filter(([, entry]) => entry.plugin === owned.handle && entry.session.instanceId === owned.target.instanceId && entry.session.app.id === owned.target.app.id);
      const settled = await saveNewestRevisionV1(async (): Promise<DocumentTransferNoticeV1 | undefined> => {
        let detachedDocumentId: string | null = null;
        if (sessions().length === 0) {
          const identity = await owned.handle.readAppDocumentIdentity(owned.target.instanceId);
          if (identity.parent_document_id !== null && documentHeldByAnotherInstanceV1(core.openDocumentSessionsRef.current.values(), owned.handle, owned.target.instanceId, identity.parent_document_id)) detachedDocumentId = identity.parent_document_id;
        }
        if (sessions().length === 0 && detachedDocumentId === null) {
          const hostOwner = core.sessionRef.current;
          const held = (): boolean => {
            if (saveBlock() !== undefined) return false;
            const host = core.sessionRef.current;
            if (host?.pluginId === owned.target.pluginId && host.instanceId === owned.target.instanceId && host.app.id === owned.target.app.id) return true;
            return host !== null && parsePanelState(host.viewState)?.spawnedApps.some((entry) => entry.pluginId === owned.target.pluginId && entry.appId === owned.target.app.id && entry.instanceId === owned.target.instanceId) === true;
          };
          await keepOrReattachProgramDocument({ handle: owned.handle, app: owned.target.app }, owned.target.instanceId, rawFile, task, hostOwner, held);
        }
        await core.documentAttachmentLane(owned.handle, owned.target.instanceId).drain();
        if (task.signal.aborted) throw task.signal.reason;
        const pending = saveBlock();
        if (pending !== undefined) return pending;
        const detachedHeld = (): boolean => detachedDocumentId !== null && saveBlock() === undefined && sessions().length === 0 && documentHeldByAnotherInstanceV1(core.openDocumentSessionsRef.current.values(), owned.handle, owned.target.instanceId, detachedDocumentId);
        const detached = detachedDocumentId === null ? null : await readDetachedDocumentArchiveV1(owned.handle, owned.target.instanceId, detachedDocumentId, task.signal, detachedHeld);
        if (detachedDocumentId !== null && detached === null) throw new Error("natural-file.archive-owner-changed");
        const attached = detached === null ? await persistAttachedProgramDocument(owned, task.signal, () => saveBlock() === undefined, () => ({ sealed: core.sealedInstancesRef.current.sealed(handle, target.pluginId, target.instanceId), operationActive: core.pluginOpInFlightRef.current.has(target.pluginId), historyActive: programTimeTravelActiveV1(core.historyStore.get(), target) })) : null;
        const expected = detached ?? (attached?.kept === true ? attached.expected : null);
        const heldArchive = attached?.heldArchive ?? detachedHeld;
        const verifyDelivery = async (): Promise<void> => {
          if (!heldArchive()) throw new Error("natural-file.export-owner-retired");
          const exportedArchive = attached === null ? await readDetachedDocumentArchiveV1(owned.handle, owned.target.instanceId, detachedDocumentId!, task.signal, heldArchive) : await readOwnedDocumentArchiveV1(owned.handle, attached.entry, attached.runtimeKey, core.openDocumentSessionsRef.current, heldArchive, task.signal);
          const matches = exportedArchive !== null && (attached?.kept === false && !(exportedArchive instanceof Uint8Array)
            ? await sameOwnedArchiveV1(exportedArchive, attached.archive, task.signal)
            : expected !== null && sameLocalDocumentArchiveV1(exportedArchive instanceof Uint8Array ? exportedArchive : encodeDocumentArchiveBytes(exportedArchive), expected));
          if (task.signal.aborted || !heldArchive() || !matches) throw task.signal.reason ?? new Error("natural-file.saved-revision-changed");
        };
        const host = core.sessionRef.current;
        const spawned = host === null ? undefined : parsePanelState(host.viewState)?.spawnedApps.find(entry => entry.pluginId === owned.target.pluginId && entry.appId === owned.target.app.id && entry.instanceId === owned.target.instanceId);
        const primary = host?.pluginId === owned.target.pluginId && host.instanceId === owned.target.instanceId && host.app.id === owned.target.app.id;
        const scheduler = core.treeWindowSchedulerRef.current;
        const resourceBodies = primary ? [...owned.target.app.windowKinds.map(kind => `window:${kind.id}`), ...core.extraWindowInstancesRef.current.map(window => `window:${window.id}`)] : spawned === undefined ? [] :
          (core.spawnedWorkspacesRef.current.read(spawned)?.windows ?? []).map(window => `window:${spawnedWindowInstanceIdV1(spawned.id, window.id)}`);
        const releaseResources = scheduler?.deferResourceContinuations(resourceBodies);
        try {
          await deliverNaturalMediaFileV1(declaration === null ? null : () =>
            downloadDeclaredMediaFileV1({ instanceId: owned.target.instanceId, declaration, port: owned.handle, signal: task.signal, current: heldArchive, progress: task.progress, sinkFactory: delivery === undefined ? shellSegmentedDownloadSinkFactory : async () => {
              const sink = await shellSegmentedDownloadSinkFactory(delivery.filename, delivery.mediaType);
              try { return await delivery.wrap(sink); }
              catch (reason) { await sink.abort(reason).catch(() => undefined); throw reason; }
            }, beforeDelivery: verifyDelivery }),
          verifyDelivery, async () => {
            if (delivery !== undefined || exportMedia === undefined) throw new Error("natural-file.exporter-unavailable");
            const artifact = await exportMedia(owned.target.instanceId, NATURAL_FILE_PORT_ID);
            if (artifact === null || task.signal.aborted) throw task.signal.reason ?? new Error("natural-file.export-empty");
            await verifyDelivery();
            if (!naturalMediaDescriptorMatchesV1(decodePackValue(artifact.descriptor), format)) throw new Error("natural-file.export-descriptor-mismatch");
            downloadMediaExportBytes(file, format.mediaType, artifact.data);
          });
        } finally {
          releaseResources?.();
        }
      }, { signal: task.signal, onRetry: () => task.progress(0, 1) });
      if (settled !== undefined) return notifyDocumentTransfer(settled, file, "info");
      task.progress(1, 1);
      notifyDocumentTransfer(converts ? "file-saved-converted" : "file-saved", file, "info");
    } catch (error) {
      const blocked = saveBlock();
      if (blocked !== undefined) return notifyDocumentTransfer(blocked, file, "info");
      if (!documentLoadCancelledV1(error, task.signal)) {
        const refusal = naturalFileRefusalV1(error);
        const notice = refusal === null ? null : appFaultNoticeV1(refusal, target.app, core.uiTerminologyRef.current);
        if (notice !== null) return showTransientNoticeRef.current(notice.text, notice.kind, notice.code);
        console.error(`[os-shell] ${documentTransferNoticeCodeV1("file-save-failed")} ${target.pluginId}#${target.instanceId}`, error);
      }
      notifyDocumentTransfer(task.signal.aborted ? "file-save-cancelled" : "file-save-failed", file, task.signal.aborted ? "info" : "error");
    } finally {
      task.finish();
      transferInFlightRef.current = false;
    }
  };
  const settleProgramRetirements = (signal?: AbortSignal): Promise<void> => settleProgramRetirementsV1(core.programRetirementsInFlightRef.current, { signal });
  const activeBrowserAttachment = (key: string | null = null, replacing = false) => {
    const session = resolveSyncTargetSession();
    if (session === null) return undefined;
    const entry = uniqueLibraryAttachmentV1(core.openDocumentSessionsRef.current, { pluginId: session.pluginId, appId: session.app.id, instanceId: session.instanceId }, key);
    if (replacing && entry === null) throw new Error("document-switch.unsaved");
    return entry ? { session, runtimeKey: entry[0], entry: entry[1] } : undefined;
  };
  const initializeNewDocument = async (handle: PluginWasmHandle, app: AppDefinition, instanceId: number, task: Readonly<{ signal: AbortSignal; progress: (completed: number, total: number | null) => void }>): Promise<void> => {
    const manifest = core.loadedPluginsRef.current.find((entry) => entry.handle === handle)?.manifest;
    if (!appOffersRegisteredExamples(app, examplesForApp(manifest?.examples ?? [], app).length)) return;
    const base = core.sessionRef.current?.viewState ?? { locale: core.uiLocaleRef.current, terminology: core.uiTerminologyRef.current };
    const viewState = newDocumentViewStateV1(spawnedProgramViewStateV1(base, app), app.windowKinds, core.uiLocaleRef.current, core.uiTerminologyRef.current);
    const fresh: ActiveSession = { pluginId: handle.pluginId, instanceId, app, viewState };
    const action = buildActiveExampleAction(app.controllerId, EMPTY_EXAMPLE_ID);
    const effects = await settleNewDocumentActionV1({
      signal: task.signal,
      subscribe: listener => handle.subscribeOperationCompletions(instanceId, listener),
      dispatch: () => handle.handleAction(instanceId, encodeWindowActionInvocation(fresh, action), viewState),
      cancel: operation => handle.handleAction(instanceId, encodeWindowActionInvocation(fresh, typedOperationCancellationActionV1(action, operation)), viewState),
    });
    const archive = emptyDocumentArchiveV1(effects, coerceWireBytes);
    if (archive === null) return;
    if (!handle.loadAppDocumentArchive) throw new Error("new-document.archive-loader-unavailable");
    await handle.loadAppDocumentArchive(instanceId, archive, task.signal, (progress) => task.progress(progress.completed, progress.total));
  };
  if (scope.ownsPage) core.documents.documentLibraryViewV1.bind(shellBrowserDocumentsV1(readViteSEnv("VITE_S_BROWSER_STORE"), core.localDataDir) ? {
    initializeNew: initializeNewDocument,
    restoreMenuFocus: () => { const root = core.scope.rootRef.current; if (root) restoreShellMenuFocusV1(root); },
    programs: () => core.loadedPluginsRef.current.flatMap(({ handle, manifest }) => manifest.apps.map((app) => ({ handle, app }))),
    primaryApp: () => core.sessionRef.current?.app ?? null,
    instance: () => core.sessionRef.current?.instanceId ?? null,
    currentProgram: (handle, app, instanceId) => {
      const matches = (entry: { readonly pluginId: string; readonly appId: string; readonly instanceId: number }) => entry.pluginId === handle.pluginId && entry.appId === app.id && entry.instanceId === instanceId;
      const session = core.sessionRef.current;
      return core.loadedPluginsRef.current.some(entry => entry.handle === handle)
        && ((session !== null && matches({ pluginId: session.pluginId, appId: session.app.id, instanceId: session.instanceId })) || core.spawnedAppsRef.current.some(matches));
    },
    activeKey: () => {
      const current = activeBrowserAttachment();
      return current === undefined ? null : current.entry.persistenceBindings.find(binding => binding.kind === "browser")?.key ?? current.entry.documentId;
    },
    activeWriter: (key) => {
      const current = activeBrowserAttachment(key);
      if (current === undefined) return null;
      const attached = current.entry.persistenceBindings.find(binding => binding.kind === "browser" && binding.key === key);
      if (attached?.kind !== "browser" || attached.epoch === undefined) return null;
      const live = core.documents.browserBindingV1(key, current.entry.plugin, current.session.instanceId);
      return live.epoch === attached.epoch ? live : null;
    },
    beforeReplace: async (signal) => {
      const current = activeBrowserAttachment(null, true);
      if (current === undefined) return async () => {};
      const { session, runtimeKey, entry } = current;
      const browser = entry.persistenceBindings.find(binding => binding.kind === "browser")!;
      const key = browser.key ?? entry.documentId;
      if (core.documents.browserWriteGoneV1(browser)) {
        if ((entry.status?.pendingMutations ?? 0) > 0) throw new Error("document-switch.unsaved");
      } else {
        const saved = await persistAttachedProgramDocument({ handle: entry.plugin, target: session }, signal);
        if (!saved.kept || !saved.heldArchive()) throw new Error("document-switch.unsaved");
      }
      signal.throwIfAborted();
      if (core.openDocumentSessionsRef.current.get(runtimeKey) !== entry) throw new Error("document-switch.retired");
      core.closeDocumentRef.current(runtimeKey, entry.clientInstanceId);
      await core.documentAttachmentLane(entry.plugin, session.instanceId).drain();
      return async () => {
        if (!core.loadedPluginsRef.current.some(candidate => candidate.handle === entry.plugin)) return;
        const identity = await entry.plugin.readAppDocumentIdentity(session.instanceId);
        if (identity.parent_document_id !== entry.documentId) return;
        await core.documents.browserDocumentWritersV1.open(key, { handle: entry.plugin, instanceId: session.instanceId }, new AbortController().signal,
          (binding) => core.openDocumentRef.current(entry.openingReference, [binding], { plugin: entry.plugin, session, programHoldsDocument: true }));
      };
    },
    captureRevision: async (handle, app, instanceId, key) => {
      const owned = uniqueLibraryAttachmentV1(core.openDocumentSessionsRef.current, { pluginId: handle.pluginId, appId: app.id, instanceId }, key);
      if (!owned || owned[1].plugin !== handle) throw new Error("fresh-history.revision-unavailable");
      const [runtimeKey, entry] = owned;
      const owner = core.localDocumentOwnerRegistry.acquire({ pluginId: handle.pluginId, appId: app.id, sessionInstanceId: instanceId, runtimeKey, clientInstanceId: entry.clientInstanceId });
      const revisions = core.localSourceRevisions.acquire(owner, handle);
      if (!revisions) throw new Error("fresh-history.revision-unavailable");
      let captured = revisions.read(owner, handle);
      if (captured === null) {
        await core.localSourceRefreshRef.current(handle, instanceId);
        captured = revisions.read(owner, handle);
      }
      if (captured === null) throw new Error("fresh-history.revision-unavailable");
      return () => core.openDocumentSessionsRef.current.get(runtimeKey) === entry && revisions.read(owner, handle) === captured;
    },
    quiesce: async () => {
      await runAfterGestureLanesV1(core.scope.rootRef, async () => {});
      const open = core.sessionRef.current;
      return open === null || (await quiesceSessionWorkV1(() => core.sessionWorkRef.current.pending(open.pluginId, open.instanceId))).settled;
    },
    notify: (sentence, action) => showTransientNoticeRef.current(sentence, "info", "document.fresh-history", action),
    opening: () => [...core.openDocumentSessionsRef.current.values()].some(entry => entry.session.instanceId === core.sessionRef.current?.instanceId && entry.persistence.awaiting),
    attach: async (handle, app, instanceId, documentId, key, binding) => {
      const primary = core.sessionRef.current, schema = app.io?.artifactSchema;
      if (primary === null || schema === undefined) return null;
      const receipt = await core.openDocumentRef.current({ documentId, schema }, [binding ?? core.documents.browserBindingV1(key, handle, instanceId)], { plugin: handle, session: { pluginId: handle.pluginId, app, instanceId, viewState: spawnedProgramViewStateV1(primary.viewState, app) }, programHoldsDocument: true });
      return receipt;
    },
    importArchive: async (file) => (await supersedeGateV1(core.sessionRef).allow()) && importDocumentArchiveFile(file),
    publish: (handle, app, instanceId, name, task) => publishOpenedProgram({ handle, app, instanceId, label: name, breadcrumb: app.breadcrumb }, task, () => !task.signal.aborted),
    close: (receipt) => core.closeDocumentRef.current(receipt.runtimeKey, receipt.clientInstanceId),
    destroy: async (handle, instanceId) => {
      await core.documentAttachmentLane(handle, instanceId).drain();
      await handle.destroyApp(instanceId);
    },
    transfer: async (name, signal, run) => {
      if (!beginDocumentTransferV1(transferInFlightRef)) {
        notifyDocumentTransfer("transfer-busy", name, "info");
        throw new Error("browser-document.busy");
      }
      const task = trackDocumentTransfer(name, core.sessionRef.current?.pluginId ?? "open-file");
      const cancel = (): void => task.cancel();
      signal.addEventListener("abort", cancel, { once: true });
      if (signal.aborted) task.cancel();
      try {
        await settleProgramRetirements(task.signal);
        await run(task);
      } finally {
        signal.removeEventListener("abort", cancel);
        task.finish();
        transferInFlightRef.current = false;
      }
    },
  } : null);
  /** 📂️ Reopens the kept archive and exact selected surface under its persisted document identity. */
  const openKeptFile = async (document: LocalDocument, signal: AbortSignal, show = true): Promise<boolean> => {
    if (folderStoreRefusedV1(documentLibraryModeV1(core.localDataDir), "openKeptFile")) return false;
    if (signal.aborted || !(await supersedeGateV1(core.sessionRef).allow()) || signal.aborted) return false;
    if (!beginDocumentTransferV1(transferInFlightRef)) {
      notifyDocumentTransfer("transfer-busy", document.name, "info");
      return false;
    }
    const task = trackDocumentTransfer(document.name, document.surface?.pluginId ?? "open-file");
    const cancel = (): void => task.cancel();
    signal.addEventListener("abort", cancel, { once: true });
    if (signal.aborted) task.cancel();
    const hostOwner = core.sessionRef.current;
    let handle: PluginWasmHandle | null = null, instanceId: number | null = null;
    let receipt: Readonly<{ runtimeKey: string; clientInstanceId: string }> | null = null;
    let published = false;
    const surface = document.surface;
    const keptOwnerHeld = (): boolean => {
      const host = core.sessionRef.current;
      const kept = core.localCatalogRef.current.documents.find((entry) => entry.documentId === document.documentId);
      return surface !== undefined && hostOwner !== null && host?.pluginId === hostOwner.pluginId && host.app.id === hostOwner.app.id && host.instanceId === hostOwner.instanceId && kept?.schema === document.schema && kept.target === document.target && kept.admittedAtMs === document.admittedAtMs && kept.surface?.pluginId === surface.pluginId && kept.surface?.appId === surface.appId && (handle === null || core.loadedPluginsRef.current.some((entry) => entry.handle === handle));
    };
    const checkpoint = (completed: number): void => {
      task.signal.throwIfAborted();
      if (surface !== undefined && core.pluginOpInFlightRef.current.has(surface.pluginId)) throw new Error("natural-file.program-retiring");
      if (!keptOwnerHeld()) throw new Error("natural-file.kept-owner-retired");
      task.progress(completed, 4);
    };
    try {
      await settleProgramRetirements(task.signal);
      checkpoint(0);
      if (surface === undefined) throw new Error("natural-file.kept-surface-unavailable");
      const role = parseSurfaceAppId(surface.appId).role;
      const opening = await core.resolveArtifactOpeningWithActivationRef.current("os.open-artifact", { artifactRef: surface.appId, role, pluginId: surface.pluginId, appId: surface.appId });
      checkpoint(0);
      const owner = core.loadedPluginsRef.current.find((entry) => entry.handle.pluginId === surface.pluginId);
      const app = owner?.manifest.apps.find((entry) => entry.id === surface.appId);
      if (core.pluginOpInFlightRef.current.has(surface.pluginId)) throw new Error("natural-file.program-retiring");
      if (opening?.app.pluginId !== surface.pluginId || opening.app.appId !== surface.appId || owner === undefined || app === undefined || app.io?.artifactSchema !== document.schema) throw new Error("natural-file.kept-surface-unavailable");
      handle = owner.handle;
      const sealedSession = (entry: NonNullable<ReturnType<typeof core.openDocumentSessionsRef.current.get>>): boolean => core.sealedInstancesRef.current.sealed(entry.plugin, entry.session.pluginId, entry.session.instanceId);
      let existing = core.openDocumentSessionsRef.current.get(document.documentId);
      for (let waited = 0; existing !== undefined && keptOpenRouteV1({ sealed: sealedSession(existing) }) === "await-retirement"; waited += KEPT_OPEN_RETIREMENT_POLL_MS_V1) {
        if (waited >= KEPT_OPEN_RETIREMENT_DEADLINE_MS_V1) throw new Error("natural-file.program-retiring");
        await unthrottledPause(KEPT_OPEN_RETIREMENT_POLL_MS_V1);
        checkpoint(0);
        existing = core.openDocumentSessionsRef.current.get(document.documentId);
      }
      if (existing !== undefined) {
        if (!show) return true;
        if (existing.plugin !== handle || existing.session.app.id !== app.id || !await publishOpenedProgram({ handle, app, instanceId: existing.session.instanceId, label: document.name, breadcrumb: app.breadcrumb }, task, keptOwnerHeld)) throw new Error("natural-file.kept-document-owner-mismatch");
        published = true;
        notifyDocumentTransfer("file-opened", document.name, "info");
        return true;
      }
      const bytes = await core.readLocalDocumentRef.current(document);
      checkpoint(1);
      if (bytes === null || !handle.loadAppDocumentArchive) throw new Error("natural-file.kept-archive-unavailable");
      const archive = decodeDocumentArchiveBytes(bytes);
      instanceId = await handle.createApp(app.id);
      checkpoint(1);
      await handle.loadAppDocumentArchive(instanceId, archive, task.signal, (progress) => task.progress(progress.completed, progress.total));
      checkpoint(2);
      const identity = await handle.readAppDocumentIdentity(instanceId);
      checkpoint(2);
      if (identity.parent_document_id !== document.documentId) throw new Error("natural-file.kept-archive-identity-mismatch");
      receipt = await core.openDocumentRef.current({ documentId: document.documentId, schema: document.schema }, [localCatalogBindingV1(document)], { plugin: handle, session: { pluginId: surface.pluginId, app, instanceId, viewState: spawnedProgramViewStateV1(hostOwner!.viewState, app) } });
      checkpoint(3);
      if (receipt === null || (show && !await publishOpenedProgram({ handle, app, instanceId, label: document.name, breadcrumb: app.breadcrumb }, task, keptOwnerHeld))) throw new Error("natural-file.kept-open-refused");
      published = true;
      task.progress(4, 4);
      if (show) notifyDocumentTransfer("file-opened", document.name, "info");
      return true;
    } catch (error) {
      if (published) {
        console.error("[os-shell] kept file post-publication step failed", error);
        return true;
      }
      if (receipt !== null) core.closeDocumentRef.current(receipt.runtimeKey, receipt.clientInstanceId);
      if (instanceId !== null && handle !== null) {
        await core.documentAttachmentLane(handle, instanceId).drain().catch((failure) => console.error("[os-shell] kept document attachment retirement failed", failure));
        await handle.destroyApp(instanceId).catch((failure) => console.error("[os-shell] kept document instance retirement failed", failure));
      }
      if (!documentLoadCancelledV1(error, task.signal)) console.warn("[os-shell] kept file opening failed", error);
      notifyDocumentTransfer(task.signal.aborted ? "open-cancelled" : "file-open-failed", document.name, task.signal.aborted ? "info" : "error");
      return false;
    } finally {
      signal.removeEventListener("abort", cancel);
      task.finish();
      transferInFlightRef.current = false;
    }
  };
  /** 📂️ Opens an imported natural file through durable storage before publishing its editor. */
  const untitledDocumentName = (): string => freeDocumentNameV1(localizedLabelTextV1(NEW_DOCUMENT_COMMAND_V1.untitled, uiLocaleRef.current), core.localCatalogRef.current.documents);
  /** 💾️ File ▸ Save: keeps the focused document on this device if it is not kept yet; a kept one already saves every change.
   * Answers its document id, `null` when nothing was kept. */
  const saveDocument = async (): Promise<string | null> => {
    const owned = documentTransferTarget();
    const hostSession = core.sessionRef.current;
    if (owned === null || hostSession === null || !offersNewDocumentV1(owned.target.app)) {
      notifyDocumentTransfer("no-document", "", "info");
      return null;
    }
    if (!core.localDataDir) {
      notifyDocumentTransfer("documents-unavailable", "", "error");
      return null;
    }
    const { handle, target } = owned;
    if (!beginDocumentTransferV1(transferInFlightRef)) {
      notifyDocumentTransfer("transfer-busy", "", "info");
      return null;
    }
    const name = untitledDocumentName();
    const task = trackDocumentTransfer(name, target.pluginId);
    try {
      const current = () => !task.signal.aborted && programShown(target) && !core.pluginOpInFlightRef.current.has(target.pluginId) && core.loadedPluginsRef.current.some((entry) => entry.handle === handle);
      await runAfterGestureLanesV1(core.scope.rootRef, async () => {});
      if (!current()) throw new Error("natural-file.persistence-owner-unavailable");
      const { parent_document_id: documentId } = await handle.readAppDocumentIdentity(target.instanceId);
      if (!current()) throw new Error("natural-file.persistence-owner-unavailable");
      const library = documentLibraryModeV1(core.localDataDir);
      const kept = folderListedDocumentV1(library, core.localCatalogRef.current.documents, documentId);
      const attached = library ? uniqueLibraryAttachmentV1(core.openDocumentSessionsRef.current, { pluginId: target.pluginId, appId: target.app.id, instanceId: target.instanceId }, null) : undefined;
      if (attached === null) throw new Error("natural-file.archive-owner-ambiguous");
      if (attached !== undefined) {
        const [runtimeKey, entry] = attached, binding = entry.persistenceBindings.find((value) => value.kind === "browser");
        if (documentId === null || entry.documentId !== documentId) throw new Error("natural-file.archive-owner-changed");
        const owner = () => current() && core.openDocumentSessionsRef.current.get(runtimeKey) === entry && binding !== undefined && entry.persistenceBindings.includes(binding) && !core.documents.browserWriteGoneV1(binding);
        if (!owner()) throw new Error("natural-file.persistence-owner-unavailable");
        task.progress(0, 1);
        await saveNewestRevisionV1(async () => {
          const saved = await persistAttachedProgramDocument({ handle, target }, task.signal, owner);
          if (!saved.kept) throw new Error("program-retirement.document-too-large");
          const archive = await readOwnedDocumentArchiveV1(handle, entry, runtimeKey, core.openDocumentSessionsRef.current, () => owner() && saved.heldArchive(), task.signal);
          if (!owner() || !saved.heldArchive() || archive === null || !sameLocalDocumentArchiveV1(encodeDocumentArchiveBytes(archive), saved.expected)) throw new Error("natural-file.saved-revision-changed");
        }, { signal: task.signal });
        task.progress(1, 1);
      } else if (kept === undefined && !(await keepProgramDocument({ handle, app: target.app }, target.instanceId, "", task, hostSession, current, () => current()))) throw new Error("natural-file.persistence-refused");
      if (!current()) throw new Error("natural-file.persistence-owner-unavailable");
      notifyDocumentTransfer("document-saved", kept?.name ?? name, "info");
      return documentId;
    } catch (error) {
      console.warn(`[os-shell] ${documentTransferNoticeCodeV1("document-save-failed")}`, error);
      notifyDocumentTransfer("document-save-failed", name, "error");
      return null;
    } finally {
      task.finish();
      transferInFlightRef.current = false;
    }
  };
  /** ✏️ Lists a kept document under another name; its content and identity stay. */
  const renameDocument = async (documentId: string, raw: string): Promise<void> => {
    const kept = core.localCatalogRef.current.documents.find((entry) => entry.documentId === documentId);
    const name = documentNameV1(raw);
    if (kept === undefined || name === null || name === kept.name) return;
    if ((await core.recordLocalCatalogRef.current(admitLocalDocument({ ...kept, name }))) === null) notifyDocumentTransfer("document-rename-failed", kept.name, "error");
  };
  /** 🆕️ File ▸ New: a fresh instance of the focused app takes the empty document, is kept like any opened one and is shown; the one
   * it replaces is checkpointed and kept by the session switch, so it opens again from the local documents. */
  const newDocument = async (externalSignal?: AbortSignal): Promise<boolean> => {
    if (externalSignal?.aborted) return false;
    const owned = documentTransferTarget();
    const hostSession = core.sessionRef.current;
    if (owned === null || hostSession === null || !offersNewDocumentV1(owned.target.app)) {
      notifyDocumentTransfer("no-document", "", "info");
      return false;
    }
    const { handle, target } = owned;
    const app = target.app;
    if (!core.localDataDir) {
      notifyDocumentTransfer("documents-unavailable", "", "error");
      return false;
    }
    if (!(await supersededForNewDocumentV1(supersedeGateV1(core.sessionRef), () => core.sessionRef.current?.instanceId, hostSession.instanceId, externalSignal)) || externalSignal?.aborted) return false;
    const name = untitledDocumentName();
    if (!beginDocumentTransferV1(transferInFlightRef)) {
      notifyDocumentTransfer("transfer-busy", name, "info");
      return false;
    }
    const task = trackDocumentTransfer(name, "new-document");
    const signal = externalSignal ? AbortSignal.any([task.signal, externalSignal]) : task.signal;
    const opening = { signal, progress: task.progress };
    const held = (): boolean => !core.pluginOpInFlightRef.current.has(handle.pluginId);
    try {
      const previousIdentity = (await handle.readAppDocumentIdentity(target.instanceId)).parent_document_id;
      return await createNewDocumentV1({
        signal,
        previousIdentity,
        identity: async instanceId => (await handle.readAppDocumentIdentity(instanceId)).parent_document_id,
        create: async () => {
          const open = [...core.openDocumentSessionsRef.current.values()].find((entry) => entry.plugin === handle && entry.session.instanceId === hostSession.instanceId);
          const previous = core.localCatalogRef.current.documents.find((entry) => entry.documentId === open?.documentId);
          const instanceId = await handle.createApp(app.id);
          rememberNewDocumentFallbackV1(handle, instanceId, async () => {
            if (previous === undefined) return false;
            for (let waited = 0; transferInFlightRef.current && waited < 50; waited += 1) await new Promise<void>((next) => setTimeout(next, 100));
            return openKeptFile(previous, new AbortController().signal);
          });
          return instanceId;
        },
        empty: (instanceId) => initializeNewDocument(handle, app, instanceId, opening),
        keep: (instanceId) => keepProgramDocument({ handle, app }, instanceId, "", opening, hostSession, held, (current) => publishOpenedProgram({ handle, app, instanceId, label: name, breadcrumb: app.breadcrumb }, opening, current)),
        destroy: (instanceId) => handle.destroyApp(instanceId),
      });
    } catch (error) {
      if (externalSignal?.aborted) return false;
      if (!documentLoadCancelledV1(error, signal)) console.warn(`[os-shell] ${documentTransferNoticeCodeV1("new-document-failed")}`, error);
      notifyDocumentTransfer(signal.aborted ? "open-cancelled" : "new-document-failed", name, signal.aborted ? "info" : "error");
      return false;
    } finally {
      task.finish();
      transferInFlightRef.current = false;
    }
  };
  const returnToProgram = (program: ActiveSession | null): void => {
    const primary = core.sessionRef.current;
    if (program !== null && program.instanceId !== primary?.instanceId) focusSpawnedProgram({ pluginId: program.pluginId, appId: program.app.id, instanceId: program.instanceId, label: undefined, breadcrumb: undefined });
  };
  const openNaturalFile = (dropped?: File, bind: NaturalBindV1 | null = null, origin?: NonNullable<ReturnType<typeof documentTransferTarget>>, keeping?: Readonly<{ task: ReturnType<typeof trackDocumentTransfer>; verifySource: () => Promise<void>; declaration: MediaFileExportOperationV1["declaration"]; sourceDocumentId: string; completed: (outcome: "published" | "pending") => void }>): Promise<void> => {
    const catalog = core.hostPorts?.formatCatalog;
    const acceptedExtensions = catalog === undefined ? "" : openFileExtensionsV1([...catalog.descriptors().flatMap((descriptor) => descriptor.extensions), ...(catalog.transportExtensions ?? [])], core.loadedPluginsRef.current.flatMap((entry) => entry.manifest.apps)).join(",");
    if (session === null) return Promise.resolve(notifyDocumentTransfer("no-document", "", "info"));
    const library = documentLibraryModeV1(core.localDataDir);
    const refused = boundOpenRefusedV1(library, bind !== null && bind.captureAction === undefined, uiLocaleRef.current);
    if (refused !== null) return Promise.resolve(showTransientNoticeRef.current(refused, "warning"));
    const hostSession = core.sessionRef.current;
    let pickedName = "";
    let retainedHead: { file: File; bytes: Uint8Array } | undefined;
    let converted = false;
    let viewOnly = false;
    let refusal: ReturnType<typeof settledFaultNoticeV1> | null = null;
    const invoking = origin?.target ?? resolveSyncTargetSession();
    const invokingOwner = invoking === null ? null : core.captureProgramEffectOwner(invoking);
    type PickedOwner = { readonly handle: PluginWasmHandle; readonly app: AppDefinition };
    const ownerCurrent = (owner: PickedOwner): boolean => !core.pluginOpInFlightRef.current.has(owner.handle.pluginId)
      && openWithOwnerCurrentV1(core.loadedPluginsRef.current, owner);
    const maximumPaged = (owner: PickedOwner): number => owner.handle.openNaturalSource === undefined ? 0 : NATURAL_SOURCE_TRANSPORT_MAXIMUM_BYTES;
    const requireOwner = (owner: PickedOwner): void => {
      if (!ownerCurrent(owner)) throw new PickedFileRefusedV1("owner-unavailable");
    };
    const flow: PickedFileFlowPortV1<PickedOwner, File> = {
      select: async () => {
        const picked = dropped ?? (await requestFileSelectionV1(bind?.extensions.join(",") ?? acceptedExtensions))[0];
        if (picked !== undefined && keeping === undefined && !(await supersedeGateV1(core.sessionRef).allow())) return undefined;
        return picked;
      },
      claim: () => keeping !== undefined || beginDocumentTransferV1(transferInFlightRef),
      release: () => { if (keeping === undefined) transferInFlightRef.current = false; },
      track: (name) => keeping === undefined ? trackDocumentTransfer(name, "open-file") : { ...keeping.task, finish: () => {} },
      prepare: bind === null && keeping === undefined && catalog?.preparePickedFile !== undefined
        ? (picked, task) => catalog.preparePickedFile!(picked, task.signal, task.progress)
        : undefined,
      route: async (picked, signal) => {
        await settleProgramRetirements(signal);
        const route = await routePickedFileV1(catalog, picked, async (bytes) => {
          const head = await readPickedFileHeadV1(picked, bytes, signal);
          retainedHead = { file: picked, bytes: head };
          return head;
        }, { source: { size: picked.size, read: (start, end) => readPickedFileRangeV1(picked, start, end, signal) }, signal });
        if (route.kind !== "refused" || route.reason !== "format-unresolved") return route;
        const host = hostSession === null ? null : { pluginId: hostSession.pluginId, appId: hostSession.app.id };
        return openExtensionRouteV1({ programs: core.loadedPluginsRef.current, fileName: picked.name, host }) ?? route;
      },
      resolveOwner: async (route, picked, task) => {
        const host = hostSession === null ? null : { pluginId: hostSession.pluginId, appId: hostSession.app.id };
        const offered = (routed: { readonly handle: PluginWasmHandle; readonly app: AppDefinition } | null) => openWithCandidatesV1({ programs: core.loadedPluginsRef.current, extensions: route.resolution.format.extensions, routed, host }).filter(ownerCurrent);
        let routed: { readonly handle: PluginWasmHandle; readonly app: AppDefinition } | null = null;
        try {
          const opening = await core.resolveArtifactOpeningWithActivationRef.current("os.open-artifact", { artifactRef: route.artifactRef, role: "editor" });
          const owner = opening === null ? undefined : core.loadedPluginsRef.current.find((entry) => entry.handle.pluginId === opening.app.pluginId);
          const app = opening === null ? undefined : owner?.manifest.apps.find((candidate) => candidate.id === opening.app.appId);
          routed = owner === undefined || app === undefined ? null : { handle: owner.handle, app };
        } catch (error) {
          if (offered(null).length === 0) throw error;
        }
        const candidates = offered(routed);
        if (keeping !== undefined) {
          const exact = candidates.filter((owner) => owner.handle.importAppMedia !== undefined && matchesGeneratedMediaImportV1(owner.app, keeping.declaration));
          return exact.find((owner) => routed !== null && owner.handle === routed.handle && owner.app.id === routed.app.id) ?? (exact.length === 1 ? exact[0]! : null);
        }
        if (candidates.length < 2) return candidates[0] ?? null;
        const provider = catalog?.previewOf?.(route.kindId ?? route.resolution.format.kindId);
        const retained = retainedHead?.file === picked ? { bytes: retainedHead.bytes, totalBytes: picked.size } : undefined;
        const chosen = await core.openWithPrompts.request({
          name: picked.name,
          ...(provider === undefined ? {} : { preview: { file: picked, provider, ...(retained === undefined ? {} : { retained }) } }),
          signal: task.signal,
          options: candidates.map((owner) => ({ id: openWithOwnerIdV1(owner), label: resolveManifestLabel(core.loadedPluginsRef.current.find((entry) => entry.handle === owner.handle)!.manifest.label, uiTerminology, uiLocaleRef.current) + " · " + resolveManifestLabel(owner.app.label, uiTerminology, uiLocaleRef.current) })),
        });
        if (chosen === null) task.cancel();
        task.signal.throwIfAborted();
        const selected = candidates.find((owner) => openWithOwnerIdV1(owner) === chosen);
        if (selected === undefined) return null;
        requireOwner(selected);
        return selected;
      },
      admit: (owner, picked) => {
        requireOwner(owner);
        const format = naturalFileFormatV1(owner.app);
        if (format === null) return null;
        const intake = naturalFileIntakeV1(format, picked.size, { maximumInline: naturalFileMediaInputV1(format.formatKind).maximumBytes, maximumPaged: maximumPaged(owner) });
        return intake === "too-large" ? "file-too-large" : null;
      },
      importInto: async (owner, picked, task) => {
        requireOwner(owner);
        pickedName = picked.name;
        const format = naturalFileFormatV1(owner.app);
        const importMedia = owner.handle.importAppMedia;
        if (format === null || importMedia === undefined) throw new Error("natural-file.importer-unavailable");
        converted = naturalFileConvertsV1(owner.app, format);
        task.signal.throwIfAborted();
        const input = naturalFileMediaInputV1(format.formatKind);
        const intake = naturalFileIntakeV1(format, picked.size, { maximumInline: input.maximumBytes, maximumPaged: maximumPaged(owner) });
        if (intake === "too-large") throw new PickedFileRefusedV1("file-too-large");
        if (intake === "paged") {
          window.addEventListener("pagehide", task.cancel, { once: true });
          try {
            const tell = (told: ReturnType<typeof naturalFileToldV1>): void => {
              if (told === null) return;
              const words = settledFaultNoticeV1(told, owner.app, core.uiTerminologyRef.current);
              showTransientNoticeRef.current(words.text, words.kind, words.code);
            };
            const opened = await owner.handle.openNaturalSource!(owner.app.id, format, picked, { signal: task.signal, progress: task.progress, notice: (packed) => tell(naturalFileToldV1(packed)) }).catch((error: unknown) => {
              const told = naturalFileRefusalV1(error);
              if (told !== null && !isOpenSecretRefusalV1(error)) refusal = settledFaultNoticeV1(told, owner.app, core.uiTerminologyRef.current);
              throw error;
            });
            if (opened === null) throw new Error("natural-file.paged-source-refused");
            return opened;
          } catch (error) {
            if (isOpenSecretRefusalV1(error)) throw new PickedFileRefusedV1("password-file-too-large");
            throw error;
          } finally {
            window.removeEventListener("pagehide", task.cancel);
          }
        }
        const bytes = await readBlobBytesBoundedV1(picked, {
          signal: task.signal, maximumBytes: input.maximumBytes, chunkBytes: NATURAL_FILE_BROWSER_READ_CHUNK_BYTES_V1, progress: task.progress,
        });
        requireOwner(owner);
        task.progress(0, null);
        return openNaturalFileWithSecretV1({
          name: picked.name,
          signal: task.signal,
          create: () => { requireOwner(owner); return owner.handle.createApp(owner.app.id); },
          importBytes: (freshInstanceId, secret, signal) => {
            requireOwner(owner);
            return importMedia(freshInstanceId, input.port, input.descriptor, secret === null ? bytes : withOpenSecretV1(secret, bytes), signal);
          },
          retire: (freshInstanceId) => owner.handle.destroyApp(freshInstanceId),
          requestSecret: core.openSecretPrompts.request,
          cancel: task.cancel,
        }).catch((error: unknown) => {
          const told = naturalFileRefusalV1(error);
          if (told !== null && !isOpenSecretRefusalV1(error)) refusal = settledFaultNoticeV1(told, owner.app, core.uiTerminologyRef.current);
          throw error;
        });
      },
      commit: async (owner, instanceId, task, adopted) => {
        requireOwner(owner);
        if (keeping !== undefined) {
          const verifySourceAndOwner = async (): Promise<void> => {
            requireOwner(owner);
            await keeping.verifySource();
            requireOwner(owner);
          };
          await verifySourceAndOwner();
          const identity = await owner.handle.readAppDocumentIdentity(instanceId);
          requireOwner(owner);
          const documentId = identity.parent_document_id;
          if (!documentId || documentId === keeping.sourceDocumentId || identity.app_instance_id !== instanceId) throw new Error("media-export.destination-identity");
          const name = importedDocumentNameV1(pickedName);
          const retire = () => owner.handle.destroyApp(instanceId).catch((error: unknown) => console.warn("[os-shell] imported instance retirement failed", error));
          if (library) {
            await core.documents.keepVerifiedImportedProgramV1(owner.handle, owner.app, instanceId, name, task.signal, verifySourceAndOwner, verifySourceAndOwner);
            adopted();
            keeping.completed("published");
            await retire();
            return true;
          }
          const dataDir = core.localDataDir;
          const schema = owner.app.io?.artifactSchema;
          if (!canKeepGeneratedFolderArtifactV1(dataDir) || !schema || !owner.handle.readAppDocumentArchive) throw new Error("media-export.catalog-unavailable");
          const verify = async () => {
            const latest = await owner.handle.readAppDocumentIdentity(instanceId);
            await verifySourceAndOwner();
            if (latest.app_instance_id !== instanceId || latest.parent_document_id !== documentId || latest.base_revision !== identity.base_revision) throw new Error("media-export.destination-identity");
            if (core.localCatalogRef.current.documents.some(entry => entry.documentId === documentId)) throw new Error("media-export.destination-already-kept");
          };
          await verify();
          const archive = await owner.handle.readAppDocumentArchive(instanceId, task.signal, task.progress);
          if (archiveExcessV1(archive) !== null) throw new Error("media-export.catalog-admission-failed");
          const references = await inspectPortableArchiveV1(owner.handle, owner.app, archive, { signal: task.signal, progress: task.progress });
          if (references.length !== 0) throw new Error("media-export.archive-byte-references");
          const admission = await localArtifactAdmissionV1({ documentId, schema, name, surface: { pluginId: owner.handle.pluginId, appId: owner.app.id }, archive }, dataDir, Date.now());
          if ("refusal" in admission || encodedArchiveExcessV1(admission.archive) !== null) throw new Error("media-export.catalog-admission-failed");
          const folder = sharedBrowserFolderV1();
          const catalogOwner = core.localCatalogClientInstanceIdRef.current;
          const receipt = await folder.admitFresh(admission.binding.path, documentId, admission.archive, task.signal, verify, JSON.stringify(admission.document));
          if (receipt === null) throw new Error("media-export.catalog-admission-failed");
          adopted();
          keeping.completed("pending");
          let published = false;
          try {
            if (receipt.head.generation) {
              published = await folder.publishPending(admission.binding.path, documentId, receipt.head.generation, head => recordGeneratedFolderCatalogV1(head, dataDir, {
                ready: () => catalogOwner !== null && core.localCatalogClientInstanceIdRef.current === catalogOwner && generatedFolderCatalogReadyV1(catalogOwner),
                catalog: () => core.localCatalogRef.current,
                record: mutation => catalogOwner !== null && core.localCatalogClientInstanceIdRef.current === catalogOwner
                  ? core.recordLocalCatalogRef.current(mutation, false) : Promise.resolve(null),
              }));
            }
            if (published) keeping.completed("published");
          } catch (error) {
            console.warn("[os-shell] generated artifact publication pending", error);
          } finally {
            if (!published) notifyGeneratedFolderPublicationPendingV1();
            await retire();
          }
          return true;
        }
        const program = spacePrograms.find((entry) => entry.pluginId === owner.handle.pluginId && entry.appId === owner.app.id);
        const held = (): boolean => ownerCurrent(owner);
        const publish = (current: () => boolean) => publishOpenedProgram({ handle: owner.handle, app: owner.app, instanceId, label: program?.label, breadcrumb: program?.breadcrumb }, task, current, adopted);
        const archive = await owner.handle.readAppDocumentArchive?.(instanceId, task.signal);
        task.signal.throwIfAborted();
        requireOwner(owner);
        const excess = archive === undefined ? null : archiveExcessV1(archive);
        if (excess === null) return keepProgramDocument(owner, instanceId, pickedName, task, hostSession, held, publish);
        const locale = uiLocaleRef.current;
        const chosen = await core.openWithPrompts.request({
          name: pickedName,
          signal: task.signal,
          options: [],
          text: { title: documentTooLargeLabelV1("title", pickedName, locale), body: documentTooLargeTextV1("converted", excess, pickedName, locale), submit: documentTooLargeLabelV1("view", pickedName, locale), cancel: documentTooLargeLabelV1("cancel", pickedName, locale) },
        });
        if (chosen === null) task.cancel();
        task.signal.throwIfAborted();
        requireOwner(owner);
        holdViewOnlyV1(owner.handle, instanceId);
        viewOnly = true;
        return publish(held);
      },
      destroy: (owner, instanceId) => owner.handle.destroyApp(instanceId),
      report: (message, error) => console.warn(`[os-shell] ${documentTransferNoticeCodeV1("file-open-failed")} ${message}`, error),
      notify: (outcome) => {
        if (keeping !== undefined) return;
        if (outcome.kind === "failed" && refusal !== null) return showTransientNoticeRef.current(refusal.text, refusal.kind, refusal.code);
        if (outcome.kind === "opened" && viewOnly) return showTransientNoticeRef.current(documentTooLargeLabelV1("viewOnly", outcome.name, uiLocaleRef.current), "warning", "shell.document-view-only");
        if (outcome.kind === "refused") {
          const app = session.app.role === "viewer" || (outcome.reason !== "format-unresolved" && outcome.reason !== "owner-unavailable") ? null : session.app;
          const entry = app === null ? null : naturalFileEntryV1(app, outcome.name);
          const text = entry === null ? pickedFileRefusalTextV1(outcome.reason, outcome.name, uiLocaleRef.current) : pickedFileOtherEntryTextV1(resolveManifestLabel(entry.label, uiTerminology, uiLocaleRef.current), outcome.name, uiLocaleRef.current);
          return showTransientNoticeRef.current(text, "warning", pickedFileRefusalCodeV1(outcome.reason));
        }
        const notice: DocumentTransferNoticeV1 = outcome.kind === "opened" ? (converted ? "file-opened-converted" : "file-opened") : outcome.kind === "cancelled" ? "open-cancelled" : outcome.kind === "busy" ? "transfer-busy" : "file-open-failed";
        notifyDocumentTransfer(notice, outcome.name, outcome.kind === "failed" ? "error" : "info");
      },
    };
      return openPickedFileV1(bind === null ? flow : boundPickedFileFlowV1(flow, bind, {
        invokingAlive: () => invokingOwner !== null && core.isCurrentEffectOwner(invokingOwner),
        keep: async (owner, instanceId, task) => {
          const identity = await owner.handle.readAppDocumentIdentity(instanceId);
          const artifactId = identity.parent_document_id;
          if (artifactId === null) throw new Error("natural-file.no-document-identity");
          let snapshot: Readonly<{ hash: string; size: number }> | undefined;
          if (library) {
            await core.documents.keepVerifiedImportedProgramV1(owner.handle, owner.app, instanceId, importedDocumentNameV1(pickedName), task.signal, async (archive) => {
              snapshot = await hashArchivedArtifactV1({
                handle: owner.handle, appId: owner.app.id,
                drain: (hidden) => core.documentAttachmentLane(owner.handle, hidden).drain(),
              }, artifactId, decodeDocumentArchiveBytes(archive), task.signal, identity.base_revision);
              const current = await owner.handle.readAppDocumentIdentity(instanceId);
              if (current.parent_document_id !== artifactId || current.base_revision !== identity.base_revision || current.app_instance_id !== instanceId) throw new Error("natural-file.archive-owner-changed");
            });
            if (snapshot === undefined) throw new Error("natural-file.capture-source-unavailable");
            return { artifactId, snapshot, retireImportedInstance: true } as const;
          }
          const kept = await keepProgramDocument(owner, instanceId, pickedName, task, hostSession, () => !core.pluginOpInFlightRef.current.has(owner.handle.pluginId), async () => {
            const port: Parameters<typeof verifyKeptArtifactV1>[0] = {
              openPrograms: () => [],
              plugin: (pluginId) => pluginId === owner.handle.pluginId ? { handle: owner.handle, apps: [owner.app] } : undefined,
              loadPlugin: async () => { throw new Error("link-read.target-unavailable"); },
              keptDocument: (id) => core.localCatalogRef.current.documents.find(document => document.documentId === id),
              readKept: (document) => core.readLocalDocumentRef.current(document),
              drain: (handle, hidden) => core.documentAttachmentLane(handle as PluginWasmHandle, hidden).drain(),
              blob: async () => undefined,
            };
            if (bind.captureAction === undefined) await verifyKeptArtifactV1(port, artifactId, owner.app.dialect, task.signal, identity.base_revision);
            else snapshot = await hashKeptArtifactV1(port, artifactId, owner.app.dialect, task.signal, identity.base_revision);
            const current = await owner.handle.readAppDocumentIdentity(instanceId);
            if (current.parent_document_id !== artifactId || current.base_revision !== identity.base_revision || current.app_instance_id !== instanceId) throw new Error("natural-file.archive-owner-changed");
            return true;
          });
          return kept ? { artifactId, snapshot } : null;
        },
        show: async (owner, instanceId, task) => {
          if (!hostMode) return false;
          const program = spacePrograms.find((entry) => entry.pluginId === owner.handle.pluginId && entry.appId === owner.app.id);
          return publishOpenedProgram({ handle: owner.handle, app: owner.app, instanceId, label: program?.label ?? pickedName, breadcrumb: program?.breadcrumb }, task, () => !core.pluginOpInFlightRef.current.has(owner.handle.pluginId));
        },
        returnToInvoker: () => returnToProgram(invoking),
        dispatch: async (action, args) => {
          if (invoking === null || invokingOwner === null) throw new Error("natural-file.source-editor-closed");
          await dispatchNaturalBindV1(invokingOwner, action, args, (owner, verb, values) => core.onActionRef.current({ controllerId: invoking.app.controllerId, action: verb, args: values }, undefined, false, undefined, owner));
        },
        capture: async (actionId, file, args, task) => {
          if (invoking === null || invokingOwner === null) throw new Error("natural-file.source-editor-closed");
          await invokeNaturalFileActionV1({ core, effectOwner: invokingOwner, app: invoking.app, actionId, file, args, task });
        },
        tell: (text, kind) => showTransientNoticeRef.current(text, kind),
        report: (message, error) => console.warn(`[os-shell] ${message}`, error),
        locale: () => uiLocaleRef.current,
      }));
  };
  core.openKeptDocumentRef.current = async (documentId: string): Promise<boolean> => {
    const kept = folderListedDocumentV1(documentLibraryModeV1(core.localDataDir), core.localCatalogRef.current.documents, documentId);
    if (kept === undefined) return core.documents.openCreatedBrowserDocumentV1(documentId);
    return openKeptFile(kept, new AbortController().signal);
  };
  return { returnToProgram, openKeptFile, exportDocumentArchive, importDocumentArchive, importDocumentArchiveFile, exportMediaFile, saveNaturalFile, openNaturalFile, newDocument, saveDocument, renameDocument, trackDocumentTransfer, notifyDocumentTransfer, dispatch, agentBridge, session, focusedApp, focusedWindowInstancesRef, activeWindowIdRef, focusedSpawnedId, effectiveModeLayoutRef, uiKeybindingOverrides, activeUtilityByWindowIdRef, onAction, utilityGenerationFor, activeToolIdRef, toolGeneration, appLabelsOverlay, uiTerminology, uiLocale, showTransientNotice, clipboardFragmentRef, clipboardQueue, actionPaneExpandedByWindowIdRef, actionPaneStagedArgsByKeyRef, scope, openDocumentSessionsRef, localDocumentOwnerRegistry, panel, foldSpaceDirectoryRef, browserActorUiByRuntimeKeyRef, browserActorUiVersion, onBrowserActorIntent, onActionStable, focusedPanelBodyStores, treeWindowHost, panelTreeConfigCacheRef, hostMode, hostAppId, openWithFocusRole, openArtifactWithAppRef, dispatchClearDefaultApp, dispatchSetDefaultApp, openWithEntries, treeWindowGeneration, frameworkSettingsTab };
}
