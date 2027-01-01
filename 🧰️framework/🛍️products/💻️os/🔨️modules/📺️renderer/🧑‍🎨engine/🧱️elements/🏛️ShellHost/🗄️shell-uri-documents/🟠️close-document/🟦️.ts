/** 🟠️ The close document phase of useShellUriAndDocuments. */
import { cancelGuestArchiveProofV1 } from "../../🚑️guest-recovery/📦️archive-proof/🟦️.ts";
import { localizedLabelTextV1 } from "../../📣️replay-refusal/🟦️.ts";
import { NEW_DOCUMENT_COMMAND_V1 } from "../../🆕️new-document/🟦️.ts";
import { supersedeGateV1 } from "../../../🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts";
import { forgetLastPictureV1 } from "../../../🌐️World3dHost/🖼️last-picture/🟦️.ts";
import { admitProgramRetirementV1, type ProgramRetirementRequestV1 } from "../../🚪️program-retirement/🟦️.ts";
import { quiesceSessionWorkV1 } from "../../🔀️surface-switch/🟦️.ts";
import { keptViewsV1 } from "../../../💾️kept-view/🟦️.ts";
import { keptWindowConfigsV1 } from "../../../💾️kept-view/🪟️window-configs/🟦️.ts";
import { attachWhileChangesWaitV1, FIRST_SAVE_QUIET_MS_V1 } from "../../🫸️first-save/🟦️.ts";
import { awaitSavedV1, deriveSavedStateV1, guardDocumentCloseV1, type SavedStateV1 } from "../../../🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import { DOCUMENT_CLOSE_FLUSH_TIMEOUT_MS_V1, type ClosePromptV1 } from "../../🚪️close-guard/🟦️.tsx";
import { useCallback, useEffect, useMemo, useRef, useState } from "../../../⚛️react-port/🟦️.ts";
import { lastDocumentKeyV1, lastDocumentStoresV1, recallLastDocumentV1 } from "../../🗂️local-documents/🟦️.ts";
import { type BackboneWorkerRequest, encodeBackboneWorkerRequest, type PersistenceBinding } from "@semio-tech/framework/backbone";
import { syncAttachDocumentIdV1 } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { requestBackboneFilePath, requestBackboneFolderPath } from "../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { shellLabel } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { staticSiteV1 } from "../../../🛠️ShellHelpers/🧊️static-site/🟦️.ts";
import { commitLocalFoldersConfigMutationV1, folderAutosaveRefusalV1, localFolderAutoPersistenceV1, localFolderIdentityReadableV1, localFolderProgramIdentityV1, localFolderReconnectOfferV1, localFolderSupersededBindingsV1, readLocalFolderBindingsV1, type LocalFolderIdentityV1 } from "../../📎️local-folders/🟦️.tsx";
import { attachLocalFolder, detachLocalFolder, type LocalFolderBinding, type LocalFolderBindings } from "@semio-tech/framework/config/mutations";
import { reduceBootstrapUiState, reduceExecutionTargetUiState, retainInferencePortOwnerAfterCloseV1 } from "../../🪪️host-bootstrap/🟦️.tsx";
import { type SyncAttachTargetV1 } from "../../../🔄️ShellSync/🟦️.tsx";
import { canonicalSurfaceId, readViteSEnv } from "../../🔐️identity-binding/🟦️.ts";
import { shellBrowserDocumentsV1 } from "../../../📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import { SPACE_INDEX_DOCUMENT_ID } from "../../🧾️space-artifact-creation/🟦️.ts";
import { browserReopenOwnerV1, nextBrowserReopensV1, documentChangeCountV1, documentPositionV1, watchDocumentPositionV1, watchFirstDocumentEditV1 } from "../../🗃️browser-documents/🟦️.ts";
import { isBrowserFolderPathV1 } from "../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import { programHistoryKeyV1, programHistoryProjectionV1 } from "../../🪟️spawned-program/🟦️.ts";
import { EMPTY_SHELL_HISTORY_PROJECTION_V1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { tellSyncAttachFailureV1 } from "../../🧱️built-node-stores/🟦️.ts";
import type { ShellCoreAfterApplyHostEffects } from "../../⚡️host-effects/🟦️.ts";
import type { useScopeState } from "../🔶️scope/🟦️.ts";
import type { useOpenDocument } from "../🔸️open-document/🟦️.ts";
import { closeVerifiedFolderV1 } from "./🛑️folder-close.ts";
import { releaseSessionBytesV1 } from "./🧹️release.ts";

/** 🟡 Builds closeDocument, localFolderBindings, setLocalFolderBindings, rememberLocalFolder of useShellUriAndDocuments. */
export function useCloseDocumentState({ shellStateRef, openDocumentSessionsRef, cancelSpaceArtifactCreationsForRuntime, backboneWorkerRef, backgroundSpaceIndexSessionsRef, setSpaceArtifactCreationCatalog, setSpaceArtifactCreationCatalogUi, socketActorReadyRef, inferencePortOpeningRef, inferencePortOwnerRef, inferencePortAuthorityRef, inferencePortEpochRef, dispatch, retireDocumentAttachment, localDocumentOwnerRegistry, core, tutorialDrivenRef, retireBrowserActorUi, rebootstrapDiscardedSessionsRef, setInferenceHistoryByRuntimeKey, setPresencePeersByRuntimeKey, setBootstrapUiByDocument, setExecutionTargetUiByDocument, directoryScopedOwnersRef, spaceDirectoryHistoriesRef, closeDocumentRef, scope, resolveSyncTargetSession, loadedPlugins, showTransientNoticeRef, openDocument, syncBackboneUri }: { readonly shellStateRef: ShellCoreAfterApplyHostEffects["shellStateRef"] } & Pick<ReturnType<typeof useScopeState>, "openDocumentSessionsRef" | "cancelSpaceArtifactCreationsForRuntime" | "backboneWorkerRef" | "backgroundSpaceIndexSessionsRef" | "setSpaceArtifactCreationCatalog" | "setSpaceArtifactCreationCatalogUi" | "socketActorReadyRef" | "inferencePortOpeningRef" | "inferencePortOwnerRef" | "inferencePortAuthorityRef" | "inferencePortEpochRef" | "dispatch" | "retireDocumentAttachment" | "localDocumentOwnerRegistry" | "tutorialDrivenRef" | "retireBrowserActorUi" | "rebootstrapDiscardedSessionsRef" | "setInferenceHistoryByRuntimeKey" | "setPresencePeersByRuntimeKey" | "setBootstrapUiByDocument" | "setExecutionTargetUiByDocument" | "directoryScopedOwnersRef" | "spaceDirectoryHistoriesRef" | "closeDocumentRef" | "scope" | "resolveSyncTargetSession" | "loadedPlugins" | "showTransientNoticeRef" | "syncBackboneUri"> & { readonly core: ShellCoreAfterApplyHostEffects } & Pick<ReturnType<typeof useOpenDocument>, "openDocument">) {
  const discardedDocumentsRef = useRef(new Set<string>());
  const closeDocument = useCallback((runtimeKey: string, clientInstanceId?: string, workerClosed = false, recoveringBinding?: Extract<PersistenceBinding, { kind: "browser" }>) => {
    const entry = openDocumentSessionsRef.current.get(runtimeKey);
    if (!entry) return;
    if (clientInstanceId !== undefined && entry.clientInstanceId !== clientInstanceId) return;
    (window as unknown as { semioWgpuHubProjection?: { publishDocumentStatus: (documentKey: string, remote: null) => boolean } }).semioWgpuHubProjection?.publishDocumentStatus(runtimeKey, null);
    entry.creationMount?.close(new Error("document closed"));
    entry.rejectReady(new Error("document closed"));
    entry.replacements.invalidate();
    const retirement = entry.port?.retire();
    void retirement?.catch(error => undefined);
    releaseSessionBytesV1(entry);
    cancelSpaceArtifactCreationsForRuntime(runtimeKey, backboneWorkerRef.current);
    if (entry.scope?.documentId === SPACE_INDEX_DOCUMENT_ID) {
      void backgroundSpaceIndexSessionsRef.current.retire(entry.scope.spaceId, owned => owned.clientInstanceId === entry.clientInstanceId).catch(error => undefined);
      setSpaceArtifactCreationCatalog((catalog) => catalog?.clientInstanceId === entry.clientInstanceId ? null : catalog);
      setSpaceArtifactCreationCatalogUi((status) => status?.clientInstanceId === entry.clientInstanceId ? null : status);
    }
    const waiter = socketActorReadyRef.current.get(runtimeKey);
    if (waiter?.clientInstanceId === entry.clientInstanceId) {
      waiter.reject(new Error("document closed"));
      socketActorReadyRef.current.delete(runtimeKey);
    }
    const pendingInference = inferencePortOpeningRef.current;
    if (pendingInference?.owner.runtimeKey === runtimeKey) pendingInference.mailbox.close("inference-opening: document retired");
    const inferenceOwner = inferencePortOwnerRef.current;
    const retainedInferenceOwner = retainInferencePortOwnerAfterCloseV1(inferenceOwner, runtimeKey);
    if (inferenceOwner !== null && retainedInferenceOwner === null) {
      backboneWorkerRef.current?.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "service-operation", owner: inferenceOwner.owner, serviceId: inferenceOwner.serviceId, action: "close", operationEpoch: inferenceOwner.operationEpoch, payload: {} }) });
      inferencePortOwnerRef.current = retainedInferenceOwner;
      inferencePortAuthorityRef.current = null;
      inferencePortEpochRef.current = inferenceOwner.operationEpoch + 1;
      dispatch({ type: "CLEAR_INFERENCE_PORT_FOR_DOCUMENT", runtimeKey });
    }
    void retireDocumentAttachment(entry.plugin, entry.session.instanceId, entry.clientInstanceId).catch(error => undefined);
    localDocumentOwnerRegistry.retire({ pluginId: entry.session.pluginId, appId: entry.session.app.id, sessionInstanceId: entry.session.instanceId, runtimeKey, clientInstanceId: entry.clientInstanceId });
    cancelGuestArchiveProofV1(entry);
    openDocumentSessionsRef.current.delete(runtimeKey);
    const openingIds = shellStateRef.current.overlays.dialogs.filter(dialog =>
      [dialog.origin.document, dialog.target?.origin.document].some(document =>
        document?.runtimeKey === runtimeKey && document.clientInstanceId === entry.clientInstanceId),
    ).map(dialog => dialog.openingId);
    if (openingIds.length > 0) core.dispatch({ type: "RETIRE_DIALOGS", openingIds });
    const tutorial = core.tutorialRunRef.current;
    if (tutorial?.origin.document?.runtimeKey === runtimeKey && tutorial.origin.document.clientInstanceId === entry?.clientInstanceId) {
      core.tutorialTransitionEpochRef.current += 1;
      tutorialDrivenRef.current.retire();
      core.tutorialClockRef.current?.pause();
      void tutorial.stop().catch((error) => undefined);
      dispatch({ type: "SET_TUTORIAL", value: null });
    }
    retireBrowserActorUi(runtimeKey, "browser-actor-action: document retired");
    rebootstrapDiscardedSessionsRef.current.delete(runtimeKey);
    setInferenceHistoryByRuntimeKey((current) => {
      if (!(runtimeKey in current)) return current;
      const next = { ...current };
      delete next[runtimeKey];
      return next;
    });
    setPresencePeersByRuntimeKey((current) => {
      if (!(runtimeKey in current)) return current;
      const next = { ...current };
      delete next[runtimeKey];
      return next;
    });
    setBootstrapUiByDocument((current) => reduceBootstrapUiState(current, { kind: "detached", documentId: entry.documentId, ...(entry.scope === undefined ? {} : { scope: entry.scope }) }));
    setExecutionTargetUiByDocument((current) => reduceExecutionTargetUiState(current, { kind: "execution-target-cleared", documentId: entry.documentId, ...(entry.scope === undefined ? {} : { scope: entry.scope }) }));
    if (entry.scope !== undefined && directoryScopedOwnersRef.current.delete(runtimeKey)) {
      backboneWorkerRef.current?.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "directory-scope-close", scope: entry.scope }) });
    }
    const spaceDirectory = spaceDirectoryHistoriesRef.current.get(runtimeKey);
    if (spaceDirectory !== undefined) {
      spaceDirectoryHistoriesRef.current.delete(runtimeKey);
      if (![...spaceDirectoryHistoriesRef.current.values()].some((history) => history.spaceId === spaceDirectory.spaceId)) backboneWorkerRef.current?.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "directory-space-close", spaceId: spaceDirectory.spaceId }) });
    }
    if (discardedDocumentsRef.current.delete(runtimeKey)) backboneWorkerRef.current?.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "send", documentId: entry.documentId, clientInstanceId: entry.clientInstanceId, ...(entry.scope === undefined ? {} : { spaceId: entry.scope.spaceId }), message: { kind: "discardUnsaved" } }) });
    const request: BackboneWorkerRequest = { kind: "close", documentId: entry.documentId, clientInstanceId: entry.clientInstanceId, ...(entry.scope === undefined ? {} : { spaceId: entry.scope.spaceId }) };
    if (!workerClosed) backboneWorkerRef.current?.postMessage({ wire: encodeBackboneWorkerRequest(request) });
    for (const binding of entry.persistenceBindings) {
      if (binding === recoveringBinding) continue;
      void core.documents.releaseBrowserDocumentBindingV1(binding).catch(error => console.warn("[os-shell] browser writer release failed", error));
    }
  }, [localDocumentOwnerRegistry, retireBrowserActorUi]);
  closeDocumentRef.current = closeDocument;

  /** 🔗️ Opens the sync card's typed target ({@link SyncAttachTargetV1}) through {@link openDocument}: a hub space's
   * document, a folder, or a file's folder, as the session app's document.
   *
   * 🪪️ A hub binding names the surface it wants — the store worker refuses a hub binding that carries neither
   * `requestedSurfaceId` nor a previously installed target (`socket-actor-failed … installed-target-unavailable`) — the
   * session app's own canonical one, the same expression `openDocument` resolves bindings with.
   *
   * 📐️ The schema is the artifact's OWN (`AppDefinition.io.artifactSchema`), not the chrome breadcrumb: a hub plan
   * states the document's schema and `documentOpenPlanAuthority` refuses an open that differs (the gis map answered
   * `document open: authority mismatch` against the breadcrumb `"semio.gis.2d"`). The breadcrumb stays the fallback
   * for an app that declares no artifact io. */
  /** 📁️ This device's remembered folder bindings (`os.config.local-folders`, an event-sourced config facet persisted local-only
   * in this shell's own storage: never shared, never in a URL), with the attach and detach that record them. */
  const [localFolderBindings, setLocalFolderBindings] = useState<LocalFolderBindings>(() => readLocalFolderBindingsV1(scope.storage));
  const rememberLocalFolder = useCallback((binding: LocalFolderBinding) => {
    const superseded = localFolderSupersededBindingsV1(readLocalFolderBindingsV1(scope.storage), binding, core.localDataDir);
    for (const documentId of superseded) commitLocalFoldersConfigMutationV1(scope.storage, detachLocalFolder(documentId));
    setLocalFolderBindings(commitLocalFoldersConfigMutationV1(scope.storage, attachLocalFolder(binding)));
  }, [scope.storage, core.localDataDir]);
  const forgetLocalFolder = useCallback((documentId: string) => {
    forgetLastPictureV1(documentId);
    keptViewsV1.forget(documentId);
    void keptWindowConfigsV1.forget(documentId);
    setLocalFolderBindings(commitLocalFoldersConfigMutationV1(scope.storage, detachLocalFolder(documentId)));
  }, [scope.storage]);

  /** 🧷️ Attaches the focused program's document to a folder, a file or a hub. The document is addressed by the program's
   * own document identity — the id its store stamps on every envelope it publishes — so the actor admits the program's
   * edits as its own document's instead of refusing each batch as another document's (`local.backbone-scope-mismatch`,
   * e2e R2-4); a program without a document has nothing to attach. */
  const openSyncTarget = useCallback(
    async (target: SyncAttachTargetV1, programHoldsDocument = false) => {
      const targetSession = resolveSyncTargetSession();
      if (!targetSession) return;
      const plugin = loadedPlugins.find((entry) => entry.handle.pluginId === targetSession.pluginId)?.handle;
      const identity = (target.kind === "remote" && target.documentId !== null) || plugin === undefined ? null : await plugin.readAppDocumentIdentity(targetSession.instanceId);
      const documentId = syncAttachDocumentIdV1(target, identity);
      if (documentId === null) {
        showTransientNoticeRef.current(shellLabel("ui.sync.documentUnidentified"), "warning", "sync.attach.document-unidentified");
        return;
      }
      const folderPath = target.kind === "folder" ? target.path : target.kind === "file" ? target.folder : null;
      const requestedSurfaceId = targetSession.app.dialect ? canonicalSurfaceId(targetSession.app.dialect, targetSession.app.role) : undefined;
      const bindings: PersistenceBinding[] =
        target.kind === "remote"
          ? [{ kind: "hub", dataClass: "persistedShared", baseUrl: `http://${target.hostPort}`, spaceId: target.spaceId, ...(requestedSurfaceId === undefined ? {} : { requestedSurfaceId }) }]
          : [{ kind: "folder", dataClass: "persistedLocalOnly", path: target.kind === "folder" ? target.path : target.folder }];
      const appArtifactSchema = (targetSession.app as unknown as { readonly io?: { readonly artifactSchema?: string } }).io?.artifactSchema;
      const receipt = await openDocument({ documentId, schema: appArtifactSchema && appArtifactSchema.length > 0 ? appArtifactSchema : targetSession.app.breadcrumb.join(".") }, bindings, programHoldsDocument && plugin !== undefined ? { plugin, session: targetSession, programHoldsDocument } : undefined);
      if (receipt !== null && folderPath !== null) rememberLocalFolder({ documentId, pluginId: targetSession.pluginId, appId: targetSession.app.id, folder: { kind: "path", path: folderPath } });
    },
    [loadedPlugins, openDocument, rememberLocalFolder, resolveSyncTargetSession],
  );
  core.keptDocumentFolderRef.current = (binding, replacedDocumentId) => {
    if (binding.documentId !== replacedDocumentId) forgetLocalFolder(replacedDocumentId);
    rememberLocalFolder(binding);
  };
  /** 📎️ Attaches the focused program's document to a sync target as the person's gesture. Every gesture goes through here —
   * the card's Attach, the attach action, the reconnect offer — so a failure is told and logged
   * ({@link tellSyncAttachFailureV1}) and never dropped as an unhandled rejection (live fault F9: the card's `onAttach`
   * dropped the promise, so a document that did not attach said nothing). */
  const attachSyncTarget = useCallback((target: SyncAttachTargetV1, programHoldsDocument?: boolean): Promise<void> => openSyncTarget(target, programHoldsDocument).catch(tellSyncAttachFailureV1(showTransientNoticeRef.current)), [openSyncTarget]);

  const [closePrompt, setClosePrompt] = useState<ClosePromptV1 | null>(null);
  const closeRequestRef = useRef<AbortController | null>(null);
  const retirementReservationsRef = useRef(new WeakMap<object, Map<number, symbol>>());
  useEffect(() => () => { const request = closeRequestRef.current; closeRequestRef.current = null; request?.abort(); }, []);
  /** 🚪️ A person's close of a document: acknowledged-saved closes at once; otherwise the shell waits (bounded, cancellable) for the store to acknowledge, and asks before discarding when it cannot. */
  const requestCloseDocument = useCallback(async (runtimeKey: string, afterClose?: () => void): Promise<"close" | "stay"> => {
    const entry = openDocumentSessionsRef.current.get(runtimeKey);
    const name = supersedeGateV1(core.sessionRef).documentName(entry?.documentId ?? localizedLabelTextV1(NEW_DOCUMENT_COMMAND_V1.untitled, core.scope.i18n.language ?? ""));
    const seal = entry?.persistenceBindings.some(binding => binding.kind === "folder") ? entry : null;
    const ledger = core.sealedInstancesRef.current;
    if (seal && ledger.sealed(seal.plugin, seal.session.pluginId, seal.session.instanceId)) return "stay";
    const abort = new AbortController();
    closeRequestRef.current?.abort();
    closeRequestRef.current = abort;
    const isCurrent = (): boolean => closeRequestRef.current === abort && openDocumentSessionsRef.current.get(runtimeKey) === entry;
    const folder = seal !== null;
    let workerClosed = false;
    if (seal) ledger.seal(seal.plugin, seal.session.pluginId, seal.session.instanceId);
    try {
      const saved = (): SavedStateV1 => {
        if (!isCurrent()) abort.abort();
        if (workerClosed) return { kind: "saved" };
        const state = deriveSavedStateV1(shellStateRef.current.sync.syncStatusByDocumentId[runtimeKey] ?? null);
        return entry !== undefined && (state.kind === "unknown" || (folder && state.kind === "saved")) ? { kind: "unsaved", pending: 0, failure: null } : state;
      };
      const flush = async (signal: AbortSignal): Promise<"flushed" | "cancelled" | "failed"> => {
        if (!folder || !entry) return awaitSavedV1({ saved, signal, timeoutMs: DOCUMENT_CLOSE_FLUSH_TIMEOUT_MS_V1 });
        const { plugin: handle, session, clientInstanceId, documentId } = entry;
        const worker = backboneWorkerRef.current;
        if (!worker) return "failed";
        const current = () => isCurrent() && !signal.aborted && backboneWorkerRef.current === worker;
        const quiet = await quiesceSessionWorkV1(() => core.sessionWorkRef.current.pending(session.pluginId, session.instanceId));
        if (!current()) return "cancelled";
        if (!quiet.settled) return "failed";
        await core.persistProgramDocumentRef.current({ handle, session, name }, signal, { runtimeKey, clientInstanceId, current });
        if (!current()) return "cancelled";
        const result = await closeVerifiedFolderV1(worker, { documentId, clientInstanceId, requestId: crypto.randomUUID(), ...(entry.scope ? { spaceId: entry.scope.spaceId } : {}) }, current, signal, DOCUMENT_CLOSE_FLUSH_TIMEOUT_MS_V1);
        workerClosed = result === "closed" && backboneWorkerRef.current === worker;
        return workerClosed ? "flushed" : result === "cancelled" ? "cancelled" : "failed";
      };
      let discarded = false;
      const decision = await guardDocumentCloseV1({
        saved,
        isCurrent,
        signal: abort.signal,
        flush: async (signal) => {
          setClosePrompt({ runtimeKey, name, phase: "saving", failure: null, onKeep: () => abort.abort(), onRetry: () => undefined, onSaveFile: async () => false, onDiscard: () => undefined });
          return flush(signal);
        },
        confirmDiscard: () => new Promise<boolean>((resolve) => {
          const finish = (discard: boolean): void => { abort.signal.removeEventListener("abort", keep); discarded = discard; resolve(discard); };
          const keep = (): void => finish(false);
          if (abort.signal.aborted) return keep();
          abort.signal.addEventListener("abort", keep, { once: true });
          const state = saved();
          if (abort.signal.aborted) return keep();
          const ask = (failure: Readonly<{ code: string }> | null): void => setClosePrompt({
            runtimeKey, name, phase: "confirm", failure, onKeep: () => finish(false), onDiscard: () => finish(true),
            onSaveFile: async (signal) => entry !== undefined && (await core.documentTransferRef.current.exportDocumentArchive({ handle: entry.plugin, target: entry.session, signal })) === "saved",
            onRetry: () => {
              abort.signal.removeEventListener("abort", keep);
              setClosePrompt({ runtimeKey, name, phase: "saving", failure: null, onKeep: () => abort.abort(), onRetry: () => undefined, onSaveFile: async () => false, onDiscard: () => undefined });
              if (!folder) void entry?.persistence.published(false);
              void flush(abort.signal).catch(() => "failed").then(() => {
                const now = saved();
                if (abort.signal.aborted) return keep();
                if (now.kind === "saved") return resolve(true);
                abort.signal.addEventListener("abort", keep, { once: true });
                ask(now.kind === "unsaved" ? now.failure : null);
              });
            },
          });
          ask(state.kind === "unsaved" ? state.failure : null);
        }),
      });
      const foreground = closeRequestRef.current === abort;
      if (foreground) {
        closeRequestRef.current = null;
        setClosePrompt(null);
      }
      if (openDocumentSessionsRef.current.get(runtimeKey) !== entry) return "stay";
      if (!workerClosed && (!foreground || decision !== "close")) return "stay";
      if (discarded) discardedDocumentsRef.current.add(runtimeKey);
      closeDocument(runtimeKey, entry?.clientInstanceId, workerClosed);
      if (foreground) afterClose?.();
      return "close";
    } finally {
      if (seal) ledger.unseal(seal.plugin, seal.session.pluginId, seal.session.instanceId);
    }
  }, [closeDocument]);

  const trackRetirement = useCallback(<T,>(work: () => Promise<T>): Promise<T> => {
    const inFlight = core.programRetirementsInFlightRef.current;
    const running = work();
    inFlight.add(running);
    void running.then(() => inFlight.delete(running), () => inFlight.delete(running));
    return running;
  }, [core]);
  const requestProgramRetirement: ProgramRetirementRequestV1 = useCallback(async (requested, held, work) => {
    const owners = requested.filter((owner, index) => requested.findIndex(candidate => candidate.handle === owner.handle && candidate.session.instanceId === owner.session.instanceId) === index);
    if (owners.some(owner => retirementReservationsRef.current.get(owner.handle)?.has(owner.session.instanceId))) return null;
    const reservation = Symbol(), retired = new Set<typeof owners[number]>(), discardedOwners = new Set<typeof owners[number]>();
    for (const owner of owners) {
      let lane = retirementReservationsRef.current.get(owner.handle);
      if (!lane) { lane = new Map(); retirementReservationsRef.current.set(owner.handle, lane); }
      lane.set(owner.session.instanceId, reservation);
    }
    const releaseReservations = (): void => { for (const owner of owners) { const lane = retirementReservationsRef.current.get(owner.handle); if (lane?.get(owner.session.instanceId) === reservation) lane.delete(owner.session.instanceId); } };
    const abort = new AbortController();
    const signal = work === undefined ? abort.signal : AbortSignal.any([abort.signal, work.signal]);
    closeRequestRef.current?.abort();
    closeRequestRef.current = abort;
    const current = (): boolean => closeRequestRef.current === abort && held() && owners.every(owner => core.loadedPluginsRef.current.some(entry => entry.handle === owner.handle));
    const clear = (): void => { if (closeRequestRef.current === abort) { closeRequestRef.current = null; setClosePrompt(null); } };
    try {
      const admission = await admitProgramRetirementV1({
        owners, signal, current,
        quiesce: async owner => (await quiesceSessionWorkV1(() => core.sessionWorkRef.current.pending(owner.session.pluginId, owner.session.instanceId))).settled,
        seal: owner => {
          const { pluginId, instanceId } = owner.session, ledger = core.sealedInstancesRef.current;
          const already = ledger.sealed(owner.handle, pluginId, instanceId);
          ledger.seal(owner.handle, pluginId, instanceId);
          return () => { if (!already && !retired.has(owner)) ledger.unseal(owner.handle, pluginId, instanceId); };
        },
        persist: async owner => {
          setClosePrompt({ runtimeKey: owner.session.pluginId + "#" + owner.session.instanceId, name: supersedeGateV1(core.sessionRef).documentName(owner.name), phase: "saving", failure: null, onKeep: () => abort.abort(), onRetry: () => undefined, onSaveFile: async () => false, onDiscard: () => undefined });
          await (work?.persist ?? core.persistProgramDocumentRef.current)(owner, signal);
        },
        confirmDiscard: (owner, failure) => new Promise<boolean>(resolve => {
          const finish = (discard: boolean): void => { signal.removeEventListener("abort", keep); resolve(discard); };
          const keep = (): void => finish(false);
          if (signal.aborted || !current()) return keep();
          signal.addEventListener("abort", keep, { once: true });
          const runtimeKey = owner.session.pluginId + "#" + owner.session.instanceId, name = supersedeGateV1(core.sessionRef).documentName(owner.name);
          const ask = (cause: unknown): void => setClosePrompt({
            runtimeKey, name, phase: "confirm", failure: { code: cause instanceof Error ? cause.message : "program-retirement.persistence-failed" }, onKeep: keep, onDiscard: () => finish(true),
            onSaveFile: async (signal) => (await core.documentTransferRef.current.exportDocumentArchive({ handle: owner.handle, target: owner.session, signal })) === "saved",
            onRetry: () => {
              setClosePrompt({ runtimeKey, name, phase: "saving", failure: null, onKeep: keep, onRetry: () => undefined, onSaveFile: async () => false, onDiscard: () => undefined });
              void (work?.persist ?? core.persistProgramDocumentRef.current)(owner, signal).then(() => finish(true), (error: unknown) => { if (!signal.aborted) ask(error); });
            },
          });
          ask(failure);
        }),
      });
      if (admission === null) { releaseReservations(); clear(); return null; }
      if (closeRequestRef.current === abort) setClosePrompt(null);
      let started = false, settled = false, releaseRequested = false;
      const release = (): void => { abort.abort(); admission.release(); releaseReservations(); clear(); };
      return {
        current: admission.current,
        release: () => { if (started && !settled) releaseRequested = true; else release(); },
        retire: commit => trackRetirement(async () => {
          if (started) return false;
          if (!admission.current()) { release(); return false; }
          started = true;
          try {
            commit?.();
            clear();
            for (const owner of owners) {
              for (const [runtimeKey, entry] of [...openDocumentSessionsRef.current]) {
            if (entry.plugin === owner.handle && entry.session.instanceId === owner.session.instanceId && entry.session.app.id === owner.session.app.id) { if (discardedOwners.has(owner)) discardedDocumentsRef.current.add(runtimeKey); closeDocument(runtimeKey, entry.clientInstanceId); }
          }
              await core.documentAttachmentLanesRef.current.get(owner.handle)?.get(owner.session.instanceId)?.drain();
              retired.add(owner);
              await owner.handle.destroyApp(owner.session.instanceId);
            }
            return true;
          } catch (failure) {
            releaseRequested = true;
            throw failure;
          } finally {
            settled = true;
            if (releaseRequested) release();
          }
        }),
      };
    } catch (failure) {
      releaseReservations(); clear();
      console.warn("[os-shell] program retirement admission failed", failure);
      return null;
    }
  }, [closeDocument, trackRetirement]);
  core.admitProgramRetirementRef.current = requestProgramRetirement;

  /** ✂️ Detaches the attached document; a local folder binding is forgotten with it, so a reload offers nothing back. */
  const detachSyncBackbone = useCallback(() => {
    if (syncBackboneUri) {
      const runtimeKey = syncBackboneUri.replace(/^actor:\/\//, "");
      const entry = openDocumentSessionsRef.current.get(runtimeKey);
      void requestCloseDocument(runtimeKey, () => {
        if (entry !== undefined && entry.scope === undefined && entry.persistenceBindings.some((binding) => binding.kind === "folder")) forgetLocalFolder(entry.documentId);
        if (shellStateRef.current.sync.syncBackboneUri !== syncBackboneUri) return;
        dispatch({ type: "SET_SYNC_BACKBONE_URI", value: null });
        dispatch({ type: "SET_SYNC_CARD_KIND", value: null });
      });
      return;
    }
    dispatch({ type: "SET_SYNC_BACKBONE_URI", value: null });
    dispatch({ type: "SET_SYNC_CARD_KIND", value: null });
  }, [closeDocument, forgetLocalFolder, requestCloseDocument, syncBackboneUri]);

  /** 🪪️ The document identity the focused program holds, read once per program (retried while its channel comes up): the
   * key a remembered folder binding is offered back under. It is not read while the program's boot example still loads, so a
   * stored document is attached after the example and replaces it, and the example is never written over it. */
  const syncTargetProgram = resolveSyncTargetSession();
  const [exampleLoadingProgram, setExampleLoadingProgram] = useState<string | null>(null);
  const [syncProgramRead, setSyncProgramRead] = useState<Readonly<{ program: string; identity: LocalFolderIdentityV1 }> | null>(null);
  const syncProgramKey = syncTargetProgram === null ? null : `${syncTargetProgram.pluginId}#${syncTargetProgram.instanceId}#${syncTargetProgram.app.id}`;
  const syncProgramIdentity = localFolderProgramIdentityV1(syncProgramRead, syncProgramKey);
  useEffect(() => {
    const pluginId = syncTargetProgram?.pluginId;
    const instanceId = syncTargetProgram?.instanceId;
    const appId = syncTargetProgram?.app.id;
    const plugin = loadedPlugins.find((entry) => entry.handle.pluginId === pluginId)?.handle;
    setSyncProgramRead(null);
    if (pluginId === undefined || instanceId === undefined || appId === undefined || plugin === undefined || !localFolderIdentityReadableV1(pluginId, instanceId, exampleLoadingProgram)) return;
    let live = true;
    let timer: ReturnType<typeof setTimeout> | null = null;
    const read = (attempt: number): void => {
      void plugin.readAppDocumentIdentity(instanceId).then((identity) => {
        if (live) setSyncProgramRead(identity.parent_document_id === null ? null : { program: `${pluginId}#${instanceId}#${appId}`, identity: { documentId: identity.parent_document_id, pluginId, appId } });
      }, () => {
        if (live && attempt < 10) timer = setTimeout(() => read(attempt + 1), 1_000);
      });
    };
    read(0);
    return () => {
      live = false;
      if (timer !== null) clearTimeout(timer);
    };
  }, [syncTargetProgram?.pluginId, syncTargetProgram?.instanceId, syncTargetProgram?.app.id, loadedPlugins, exampleLoadingProgram]);
  /** 📂️ The remembered folder offered back for the focused program's document, while that document is not attached. */
  const folderReconnectOffer = useMemo(
    () => localFolderReconnectOfferV1(localFolderBindings, syncProgramIdentity, new Set([...openDocumentSessionsRef.current.values()].filter((entry) => entry.scope === undefined).map((entry) => entry.documentId))),
    [localFolderBindings, syncProgramIdentity, syncBackboneUri],
  );
  const [attempts, setAttempts] = useState<ReturnType<typeof nextBrowserReopensV1>>(() => new Map());
  const nextRequest = useRef(0);
  const owner = syncProgramKey && syncProgramIdentity ? browserReopenOwnerV1(syncProgramKey, syncProgramIdentity.documentId) : null;
  const browserReopening = owner === null ? null : attempts.get(owner)?.state ?? null;
  const folderReconnectBusy = browserReopening === "pending";
  const reconnectLocalFolder = useCallback((binding: LocalFolderBinding, holdsDocument?: boolean) => {
    if (owner === null || syncTargetProgram === null) return;
    const { pluginId, instanceId } = syncTargetProgram;
    const request = ++nextRequest.current;
    setAttempts(current => nextBrowserReopensV1(current, owner, request, null));
    void attachSyncTarget({ kind: "folder", path: binding.folder.path, documentId: binding.documentId }, holdsDocument).finally(() => {
      const attached = [...openDocumentSessionsRef.current.values()].some(entry =>
        entry.scope === undefined && entry.documentId === binding.documentId && entry.plugin.pluginId === pluginId && entry.session.instanceId === instanceId);
      setAttempts(current => nextBrowserReopensV1(current, owner, request, attached));
    });
  }, [owner, syncTargetProgram?.pluginId, syncTargetProgram?.instanceId, attachSyncTarget, openDocumentSessionsRef]);

  const autoPersistedRef = useRef(new Set<string>());
  const browserLibrary = shellBrowserDocumentsV1(readViteSEnv("VITE_S_BROWSER_STORE"), core.localDataDir);
  const lastDocumentReadRef = useRef(new Set<string>());
  const [editedProgram, setEditedProgram] = useState<string | null>(null);
  const [quietTurn, setQuietTurn] = useState(0);
  useEffect(() => {
    if (browserLibrary || (core.localDataDir !== undefined && !isBrowserFolderPathV1(core.localDataDir)) || syncTargetProgram === null || syncProgramKey === null) return;
    const historyKey = programHistoryKeyV1(syncTargetProgram);
    return watchFirstDocumentEditV1({
      input: window,
      changeCount: () => documentChangeCountV1(programHistoryProjectionV1(core.historyStore.get(), historyKey, EMPTY_SHELL_HISTORY_PROJECTION_V1)),
      subscribe: core.historyStore.subscribe,
      edited: () => setEditedProgram(syncProgramKey),
    });
  }, [browserLibrary, core.localDataDir, core.historyStore, syncProgramKey]);
  useEffect(() => {
    if (syncTargetProgram === null) return;
    const { pluginId, instanceId } = syncTargetProgram, historyKey = programHistoryKeyV1(syncTargetProgram);
    return watchDocumentPositionV1({
      position: () => documentPositionV1(programHistoryProjectionV1(core.historyStore.get(), historyKey, EMPTY_SHELL_HISTORY_PROJECTION_V1)),
      subscribe: core.historyStore.subscribe,
      moved: () => {
        for (const entry of openDocumentSessionsRef.current.values()) {
          if (entry.session.instanceId === instanceId && entry.plugin.pluginId === pluginId && entry.persistence.writable) void entry.persistence.published(false).catch((error: unknown) => console.warn("[os-shell] the shown position could not be saved", error));
        }
      },
    });
  }, [core.historyStore, syncProgramKey]);
  const autoAttachLocalFolder = useCallback(() => {
    if (core.hostMode || syncTargetProgram === null || syncProgramIdentity === null) return;
    if (owner === null || syncProgramKey === null) return;
    const refusal = folderAutosaveRefusalV1(staticSiteV1(), browserLibrary, core.scope.i18n.language ?? "");
    if (refusal !== null) {
      if (autoPersistedRef.current.has(owner)) return;
      autoPersistedRef.current.add(owner);
      console.error("[os-shell] folder autosave refused: a static site without the browser document library");
      showTransientNoticeRef.current(refusal, "error", "shell.static-site-unsaved");
      return;
    }
    const key = owner;
    if (autoPersistedRef.current.has(key)) return;
    const attached = new Set([...openDocumentSessionsRef.current.values()].filter((entry) => entry.scope === undefined).map((entry) => entry.documentId));
    const holdsDocument = syncTargetProgram.documentInitialized === true;
    const last = lastDocumentReadRef.current.has(syncProgramKey) ? null : recallLastDocumentV1(lastDocumentStoresV1(scope), lastDocumentKeyV1(syncProgramIdentity.pluginId, syncProgramIdentity.appId));
    const decision = localFolderAutoPersistenceV1(core.localDataDir, localFolderBindings, syncProgramIdentity, attached, holdsDocument, last, browserLibrary);
    if (decision === null) return;
    if (decision.kind === "attach" && isBrowserFolderPathV1(decision.path) && !holdsDocument && editedProgram !== syncProgramKey) return;
    const deferred = core.documentTransferRef.current.whenTransfersEnd(() => setQuietTurn((turn) => turn + 1));
    if (deferred) return deferred;
    lastDocumentReadRef.current.add(syncProgramKey);
    autoPersistedRef.current.add(key);
    if (decision.kind === "reconnect") return reconnectLocalFolder(decision.binding, holdsDocument);
    const { pluginId, instanceId } = syncTargetProgram;
    void attachWhileChangesWaitV1(pluginId, instanceId, () => quiesceSessionWorkV1(() => core.sessionWorkRef.current.pending(pluginId, instanceId), { budgetMs: FIRST_SAVE_QUIET_MS_V1 }), () => attachSyncTarget({ kind: "folder", path: decision.path }, holdsDocument));
  }, [browserLibrary, core.hostMode, core.localDataDir, syncTargetProgram?.pluginId, syncTargetProgram?.instanceId, syncProgramIdentity, localFolderBindings, syncBackboneUri, attachSyncTarget, reconnectLocalFolder, owner, syncProgramKey, editedProgram, quietTurn]);
  useEffect(() => autoAttachLocalFolder(), [autoAttachLocalFolder]);

  const browseSyncBackbonePath = useCallback(async (kind: "file" | "folder") => {
    const path = kind === "folder" ? await requestBackboneFolderPath() : await requestBackboneFilePath();
    if (path) dispatch({ type: "SET_SYNC_DRAFT_PATH", value: path });
  }, []);
  return { closeDocument, requestCloseDocument, closePrompt, forgetLocalFolder, rememberLocalFolder, attachSyncTarget, detachSyncBackbone, folderReconnectOffer, folderReconnectBusy, browserReopening, reconnectLocalFolder, browseSyncBackbonePath, syncProgramIdentity, autoAttachLocalFolder, setExampleLoadingProgram, documentEdited: syncProgramKey !== null && editedProgram === syncProgramKey };
}
