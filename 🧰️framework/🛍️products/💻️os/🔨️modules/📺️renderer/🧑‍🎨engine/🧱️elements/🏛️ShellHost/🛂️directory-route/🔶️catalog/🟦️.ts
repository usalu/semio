/** 🔶️ The catalog phase of useDirectoryAndRoute. */
import { documentLibraryModeV1, folderStoreRefusedV1 } from "../../🗂️local-documents/🚧️library-mode/🟦️.ts";
import { directorySessionAuthorityIsCurrentV1 } from "@semio-tech/framework/directory/session-refresh";
import { encodedArchiveExcessV1, tellDocumentTooLargeV1 } from "../../../🛠️ShellHelpers/💾️saved-state/📏️document-size/🟦️.ts";
import { useCallback, useEffect, useRef } from "../../../⚛️react-port/🟦️.ts";
import { encodeBackboneWorkerRequest } from "@semio-tech/framework/backbone";
import { localCatalogActorConfig } from "@semio-tech/framework/backbone/config-lane";
import { LOCAL_CATALOG_READ_DEADLINE_MS_V1, LOCAL_CATALOG_WRITE_DEADLINE_MS_V1, decodeLocalCatalogArchiveV1, foldLocalCatalogEnvelopesV1, localCatalogBindingV1, localCatalogMutationEnvelopeV1, sameLocalDocumentArchiveV1, type LocalCatalogAdmissionV1 } from "../../🗂️local-catalog/🟦️.ts";
import { folderPathsV1, unloadedDocumentsV1 } from "../../🚫️unloaded-document/🟦️.ts";
import { canKeepGeneratedFolderArtifactV1, recoverGeneratedFolderArtifactsV1, LOCAL_CATALOG_READY_V1, GENERATED_FOLDER_PUBLICATION_PENDING_V1, setGeneratedFolderCatalogReadyV1 } from "../../🗂️local-catalog/📥️artifact/generated-folder.ts";
import { awaitLocalCatalogMutationV1 } from "../../🗂️local-catalog/💾️acknowledgment/🟦️.ts";
import { LOCAL_CATALOG_CONFIG_SCHEMA, type LocalCatalog, type LocalCatalogConfigMutation, type LocalDocument } from "@semio-tech/framework/config/mutations";
import { type SpaceAdministrationIntentV1 } from "../../../🛂️SpaceAdministration/🟦️.tsx";
import type { InferencePortUiAction } from "@semio-tech/framework/inference/service";
import { applyDirectoryEventPageBootstrapV1 } from "../../📇️directory-bootstrap/🟦️.tsx";
import { mintDirectoryCommandRequestId } from "../../🧾️space-artifact-creation/🟦️.ts";
import { shellSpaceAdministrationRequest } from "../../🏠️space-administration/🟦️.ts";
import type { ShellCoreAfterBackboneWorker } from "../../🧵️backbone-worker/🟦️.ts";

/** 🔷 Builds catalog, pluginFilter, plugins, scope of useDirectoryAndRoute. */
export function useCatalogState({ core }: { readonly core: ShellCoreAfterBackboneWorker }) {
  const {
    catalog, pluginFilter, plugins, scope, hostMode, dispatch, session, hostPlugin, landingApp, sessionRef,
    shellRouteLedgerRef, shellSessionLaneRef, backboneWorkerRef, shellSessionIdRef, shellActorIdRef, identity,
    setIdentity, setIdentityOffline, setHubSessionRefused, verifiedSessionAuthority, setVerifiedSessionAuthority,
    verifiedSessionAuthorityRef, sessionRefreshRef, hubSessionPortRef, hubEnv, hubSessionCapability,
    identityResolutionRef, directoryHomeOwnerRef, directoryHomeOpeningRef, directoryBootstrapEpochRef,
    setDirectoryBootstrapUi, refreshDirectoryHomeRef, handleDirectoryEventPageRef, handleDirectoryBootstrapFailureRef,
    uiLocaleRef, uiTerminologyRef, retireDirectoryHomeOwner, spaceAdministration, setSpaceAdministration,
    spaceAdministrationEpochRef, inferencePortEpochRef, inferencePortOwnerRef, inferencePortAuthorityRef,
    retiredSessionDocumentOwnersRef, inferencePortOpeningRef, setInferenceHistoryByRuntimeKey,
    inferenceHistoryByRuntimeKeyRef, identitySnapshotResolverRef, identityClientInstanceIdRef, identityBootstrapAbortRef,
    localDataDir, setLocalCatalog, localCatalogRef, localCatalogClientInstanceIdRef, localDocumentOwnersRef,
    presenceCursorRef, openDocumentSessionsRef, ensureBackboneWorker, showTransientNoticeRef
  } = core;
  //#region FrameworkOsShell
  //#region 🗂️LocalCatalog
  const catalogCommitAbortRef = useRef<AbortController | null>(null);
  const catalogCommitQueueRef = useRef<Promise<LocalCatalog | null>>(Promise.resolve(null));
  useEffect(() => {
    const worker = ensureBackboneWorker();
    const clientInstanceId = crypto.randomUUID();
    const abort = new AbortController();
    catalogCommitAbortRef.current = abort;
    localCatalogClientInstanceIdRef.current = clientInstanceId;
    worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "open", clientInstanceId, ...localCatalogActorConfig(shellActorIdRef.current, {maximumItems:1024,maximumCopyBytes:65536,maximumCapacityBytes:65536,maximumReleaseBytes:65536,maximumDepth:64}, localDataDir) }) });
    return () => {
      abort.abort();
      if (catalogCommitAbortRef.current === abort) catalogCommitAbortRef.current = null;
      if (localCatalogClientInstanceIdRef.current === clientInstanceId) localCatalogClientInstanceIdRef.current = null;
      worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "close", documentId: LOCAL_CATALOG_CONFIG_SCHEMA, clientInstanceId }) });
    };
  }, [ensureBackboneWorker, localDataDir]);

  /** 💾️ Writes one kept document into its folder lane and VERIFIES it: the worker actor stays open until a folder read-back
   * returns exactly the archive that was written (each `persisted` status asks for a fresh read), so a stale folder or a
   * failed PUT never counts as kept. `false` once the deadline passes. */
  const writeLocalDocumentRef = useRef(async (_admission: LocalCatalogAdmissionV1): Promise<boolean> => false);
  writeLocalDocumentRef.current = async (admission: LocalCatalogAdmissionV1): Promise<boolean> => {
    if (folderStoreRefusedV1(documentLibraryModeV1(localDataDir), "writeLocalDocumentRef")) return false;
    const excess = encodedArchiveExcessV1(admission.archive);
    if (excess !== null) {
      tellDocumentTooLargeV1("kept", excess, admission.document.name || admission.document.documentId, uiLocaleRef, showTransientNoticeRef);
      return false;
    }
    const worker = ensureBackboneWorker();
    const clientInstanceId = crypto.randomUUID();
    const { documentId, schema } = admission.document;
    if (openDocumentSessionsRef.current.has(documentId) || folderPathsV1([admission.binding]).some((folder) => unloadedDocumentsV1.holds(folder, documentId))) return false;
    let submitted = false;
    const submit = (): void => {
      if (submitted) return;
      submitted = true;
      const wire = encodeBackboneWorkerRequest({ kind: "send", documentId, clientInstanceId, message: { kind: "localDocumentArchive", archive: admission.archive, ...(admission.references === undefined ? {} : { references: admission.references }) } });
      worker.postMessage({ wire }, [wire.buffer]);
    };
    const verified = new Promise<boolean>((resolve) => {
      const settle = (written: boolean): void => {
        clearTimeout(deadline);
        localDocumentOwnersRef.current.delete(clientInstanceId);
        resolve(written);
      };
      const deadline = setTimeout(() => settle(false), LOCAL_CATALOG_WRITE_DEADLINE_MS_V1);
      localDocumentOwnersRef.current.set(clientInstanceId, {
        status: (persisted) => {
          if (submitted && persisted) worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "send", documentId, clientInstanceId, message: { kind: "externalChanged" } }) });
        },
        absent: submit,
        archive: (archive) => {
          if (sameLocalDocumentArchiveV1(archive, admission.archive)) settle(true);
          else if (!submitted) {
            const kept = localCatalogRef.current.documents.find(entry => entry.documentId === documentId);
            if (kept?.target === admission.document.target && kept.schema === schema) submit();
            else settle(false);
          }
        },
      });
    });
    worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "open", actorIdentityGrant: {maximumItems:1024,maximumCopyBytes:65536,maximumCapacityBytes:65536,maximumReleaseBytes:65536,maximumDepth:64}, clientInstanceId, documentId, schema, bindings: [admission.binding], actor: shellActorIdRef.current }) });
    const written = await verified;
    worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "close", documentId, clientInstanceId }) });
    return written;
  };

  /** 📖️ Reads one kept document's archive back from its lane, or `null` when the lane holds none before the deadline. */
  const readLocalDocumentRef = useRef(async (_document: LocalDocument): Promise<Uint8Array | null> => null);
  readLocalDocumentRef.current = async (document: LocalDocument): Promise<Uint8Array | null> => {
    const worker = ensureBackboneWorker();
    const clientInstanceId = crypto.randomUUID();
    const read = new Promise<Uint8Array | null>((resolve) => {
      const settle = (archive: Uint8Array | null): void => {
        clearTimeout(deadline);
        localDocumentOwnersRef.current.delete(clientInstanceId);
        resolve(archive);
      };
      const deadline = setTimeout(() => settle(null), LOCAL_CATALOG_READ_DEADLINE_MS_V1);
      localDocumentOwnersRef.current.set(clientInstanceId, { absent: () => settle(null), archive: settle });
    });
    worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "open", actorIdentityGrant: {maximumItems:1024,maximumCopyBytes:65536,maximumCapacityBytes:65536,maximumReleaseBytes:65536,maximumDepth:64}, clientInstanceId, documentId: document.documentId, schema: document.schema, bindings: [localCatalogBindingV1(document)], actor: shellActorIdRef.current }) });
    const archive = await read;
    worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "close", documentId: document.documentId, clientInstanceId }) });
    return archive;
  };

  /** 🧾️ Records one catalog mutation as ONE envelope to the store worker, which folds its sparse diff through the twin of the
   * central applier, persists the catalog to the folder lane and answers with the resulting archive — that archive is the
   * projection the shell renders. Until it arrives the shell shows the optimistic projection: the same diff through the same
   * twin applier ({@link foldLocalCatalogEnvelopesV1}), replaced by the store's result. Without an open facet nothing is recorded. */
  const recordLocalCatalogRef = useRef(async (_mutation: LocalCatalogConfigMutation, _optimistic = true): Promise<LocalCatalog | null> => null);
  recordLocalCatalogRef.current = (mutation: LocalCatalogConfigMutation, optimistic = true): Promise<LocalCatalog | null> => {
    if (folderStoreRefusedV1(documentLibraryModeV1(localDataDir), "recordLocalCatalogRef")) return Promise.resolve(null);
    const clientInstanceId = localCatalogClientInstanceIdRef.current;
    const abort = catalogCommitAbortRef.current;
    if (clientInstanceId === null || abort === null) return Promise.resolve(null);
    const worker = ensureBackboneWorker();
    const commit = catalogCommitQueueRef.current.catch(() => null).then(async () => {
      if (localCatalogClientInstanceIdRef.current !== clientInstanceId || catalogCommitAbortRef.current !== abort || backboneWorkerRef.current !== worker) return null;
      const envelope = localCatalogMutationEnvelopeV1(shellActorIdRef.current, mutation, localCatalogRef.current);
      const next = optimistic ? foldLocalCatalogEnvelopesV1(localCatalogRef.current, [envelope]) : null;
      return awaitLocalCatalogMutationV1({
        mutation, signal: abort.signal, timeoutMs: LOCAL_CATALOG_WRITE_DEADLINE_MS_V1,
        current: () => localCatalogClientInstanceIdRef.current === clientInstanceId && catalogCommitAbortRef.current === abort && backboneWorkerRef.current === worker,
        subscribe: (listener) => {
          if (localDocumentOwnersRef.current.has(clientInstanceId)) throw new Error("local-catalog.commit-owner-busy");
          const owner = { status: listener.status, archive: (bytes: Uint8Array): void => { const catalog = decodeLocalCatalogArchiveV1(bytes); if (catalog !== undefined) listener.archive(catalog); } };
          localDocumentOwnersRef.current.set(clientInstanceId, owner);
          return () => { if (localDocumentOwnersRef.current.get(clientInstanceId) === owner) localDocumentOwnersRef.current.delete(clientInstanceId); };
        },
        submit: () => {
          worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "send", documentId: LOCAL_CATALOG_CONFIG_SCHEMA, clientInstanceId, message: { kind: "localMutations", envelopes: [envelope] } }) });
          if (next !== null) {
            localCatalogRef.current = next;
            setLocalCatalog(next);
          }
        },
        probe: () => worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "send", documentId: LOCAL_CATALOG_CONFIG_SCHEMA, clientInstanceId, message: { kind: "externalChanged" } }) }),
      });
    });
    catalogCommitQueueRef.current = commit;
    return commit;
  };
  useEffect(() => {
    if (documentLibraryModeV1(localDataDir) || !canKeepGeneratedFolderArtifactV1(localDataDir)) return;
    const abort = catalogCommitAbortRef.current;
    if (abort === null) return;
    const client = localCatalogClientInstanceIdRef.current;
    if (client === null) return;
    let ready = false;
    abort.signal.addEventListener("abort", () => setGeneratedFolderCatalogReadyV1(client, false), { once: true });
    globalThis.addEventListener(LOCAL_CATALOG_READY_V1, (event) => {
      if ((event as CustomEvent).detail !== client || abort.signal.aborted) return;
      ready = true;
      setGeneratedFolderCatalogReadyV1(client, true);
      globalThis.dispatchEvent(new Event(GENERATED_FOLDER_PUBLICATION_PENDING_V1));
    }, { signal: abort.signal });
    recoverGeneratedFolderArtifactsV1(localDataDir, abort.signal, {
      ready: () => ready && localCatalogClientInstanceIdRef.current === client,
      catalog: () => localCatalogRef.current,
      record: mutation => recordLocalCatalogRef.current(mutation, false),
    });
  }, [ensureBackboneWorker, localDataDir]);
  //#endregion 🗂️LocalCatalog

  handleDirectoryEventPageRef.current = (message) => {
    const owner = directoryHomeOwnerRef.current;
    const worker = backboneWorkerRef.current;
    if (!owner || !worker || message.bootstrapEpoch !== owner.bootstrapEpoch) return;
    setDirectoryBootstrapUi({ kind: "pending", throughSeqInclusive: message.throughSeqInclusive, cancellable: true });
    void applyDirectoryEventPageBootstrapV1(
      owner,
      message,
      (request) => worker.postMessage({ wire: encodeBackboneWorkerRequest(request) }),
      async (appliedOwner) => {
        const current = sessionRef.current;
        if (!current || current.pluginId !== appliedOwner.plugin.pluginId || current.app.id !== appliedOwner.app.id || current.instanceId !== appliedOwner.instanceId) throw new Error("directory-bootstrap.visible-owner-stale");
        await refreshDirectoryHomeRef.current(current);
      },
    ).then((result) => {
      if (directoryHomeOwnerRef.current !== owner) return;
      if (owner.abort.signal.aborted) directoryHomeOwnerRef.current = null;
      setDirectoryBootstrapUi(result.state);
    });
  };

  handleDirectoryBootstrapFailureRef.current = (message) => {
    const owner = directoryHomeOwnerRef.current;
    const worker = backboneWorkerRef.current;
    if (!owner || !worker || message.bootstrapEpoch !== owner.bootstrapEpoch) return;
    if (message.retryable) {
      setDirectoryBootstrapUi({ kind: "retrying", throughSeqInclusive: owner.pending?.throughSeqInclusive ?? 0 });
      return;
    }
    directoryHomeOwnerRef.current = null;
    void retireDirectoryHomeOwner(owner, worker);
    setDirectoryBootstrapUi({ kind: "fault", code: `directory-bootstrap.${message.code}` });
  };

  const cancelDirectoryBootstrap = useCallback(() => {
    const owner = directoryHomeOwnerRef.current;
    const worker = backboneWorkerRef.current;
    if (!owner || !worker) return;
    directoryHomeOwnerRef.current = null;
    void retireDirectoryHomeOwner(owner, worker).finally(() => {
      if (!directoryHomeOwnerRef.current) setDirectoryBootstrapUi({ kind: "idle" });
    });
  }, [retireDirectoryHomeOwner]);

  /** 🎬️ The pane's ONLY path to the wire. An intent the current canonical page does not authorize
   * produces no request at all, so an unauthorized control can never reach the hub even if the DOM
   * is tampered with; `close` additionally retires the epoch so a late worker message is dropped. */
  const dispatchSpaceAdministrationIntent = useCallback((intent: SpaceAdministrationIntentV1) => {
    const state = spaceAdministration;
    const worker = backboneWorkerRef.current;
    if (state === null || worker === null || state.operationEpoch !== spaceAdministrationEpochRef.current) return;
    const request = shellSpaceAdministrationRequest(state, intent, mintDirectoryCommandRequestId());
    if (request === null) return;
    if (intent.kind === "close") {
      spaceAdministrationEpochRef.current += 1;
      setSpaceAdministration(null);
    }
    worker.postMessage({ wire: encodeBackboneWorkerRequest(request) });
  }, [spaceAdministration]);

  useEffect(() => () => {
    const worker = backboneWorkerRef.current;
    const operationEpoch = spaceAdministrationEpochRef.current;
    if (worker) worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "directory-administration-close", operationEpoch }) });
    spaceAdministrationEpochRef.current = operationEpoch + 1;
    setSpaceAdministration(null);
  }, [identity, verifiedSessionAuthority?.authorizationGeneration, verifiedSessionAuthority?.sessionBindingSha256]);

  /** 💡️ Relays one operator intent to the worker-owned port. Nothing is applied locally: `cancel`
   * and `approve` only ask, and the phase moves solely on the worker's own next status. `close`
   * waits for the worker's exact server-confirmed retirement. */
  const dispatchInferencePortIntent = useCallback((runtimeKey: string, action: InferencePortUiAction) => {
    const worker = backboneWorkerRef.current;
    const operationEpoch = inferencePortEpochRef.current;
    const owner = inferencePortOwnerRef.current;
    if (!worker || owner === null || owner.runtimeKey !== runtimeKey || owner.operationEpoch !== operationEpoch) return;
    if (action.kind !== "close" && !directorySessionAuthorityIsCurrentV1(inferencePortAuthorityRef.current, verifiedSessionAuthorityRef.current)) return;
    worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "service-operation", owner: owner.owner, serviceId: owner.serviceId, action: action.kind, operationEpoch, payload: action.payload ?? {} }) });
  }, []);
  return { inferencePortOpeningRef, backboneWorkerRef, inferencePortEpochRef, inferencePortOwnerRef, inferencePortAuthorityRef, dispatch, openDocumentSessionsRef, retiredSessionDocumentOwnersRef, inferenceHistoryByRuntimeKeyRef, setInferenceHistoryByRuntimeKey, shellActorIdRef, identityBootstrapAbortRef, hubEnv, sessionRefreshRef, hubSessionPortRef, verifiedSessionAuthorityRef, setVerifiedSessionAuthority, setIdentityOffline, setHubSessionRefused, shellSessionIdRef, identityClientInstanceIdRef, hubSessionCapability, ensureBackboneWorker, identitySnapshotResolverRef, setIdentity, identity, verifiedSessionAuthority, hostPlugin, landingApp, session, directoryBootstrapEpochRef, directoryHomeOpeningRef, sessionRef, uiLocaleRef, uiTerminologyRef, refreshDirectoryHomeRef, retireDirectoryHomeOwner, directoryHomeOwnerRef, setDirectoryBootstrapUi, presenceCursorRef, hostMode, scope, identityResolutionRef, shellSessionLaneRef, shellRouteLedgerRef, plugins, pluginFilter, catalog, writeLocalDocumentRef, readLocalDocumentRef, recordLocalCatalogRef, cancelDirectoryBootstrap, dispatchSpaceAdministrationIntent, dispatchInferencePortIntent };
}
