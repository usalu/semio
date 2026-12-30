/** 🔸️ The open document phase of useShellUriAndDocuments. */
import { documentContentExportV1 } from "../../../🛠️ShellHelpers/💾️saved-state/📏️document-size/📤️content-export/🟦️.ts";
import { naturalFileFormatV1 } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { storageLimitV1 } from "../../../📚️DocumentLibrary/🧱️storage-limit/🟦️.ts";
import { documentSharingKeyV1 } from "../../../../../../🏪️store/👷️worker/🪪️sharing-key/🟦️.ts";
import { FolderArchivePersistenceV1, FolderReadBackRouteV1, LatestDocumentReplacementV1, parkDocumentOpeningReplacementV1, runDocumentOpeningAttemptV1, settleDocumentOpeningReplacementV1, type DocumentOpeningReceiptV1 } from "../../🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
import { createArtifactCreationCatalogMountV1 } from "../../🌱️artifact-creation/🚪️ready-opening/🟦️.ts";
import { useCallback, useEffect, useRef } from "../../../⚛️react-port/🟦️.ts";
import { type DocumentScope } from "@semio-tech/framework/document/scope";
import { type DocumentArchivePack } from "@semio-tech/framework/wire-contracts";
import { type BackboneWorkerRequest, encodeBackboneWorkerRequest, type PersistenceBinding, documentRuntimeKeyV1 } from "@semio-tech/framework/backbone";
import { archiveExcessV1, DocumentFillWatchV1, documentTooLargeReasonV1, encodeSavableArchiveV1, shownSyncStatusV1, tellDocumentFillingV1 } from "../../../🛠️ShellHelpers/💾️saved-state/📏️document-size/🟦️.ts";
import { saveFailureTextV1 } from "../../../🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import { readOwnedDocumentArchiveV1 } from "./🔏️archive-owner/🟦️.ts";
import { SpaceDirectoryHistoryV1 } from "../../📇️space-directory/🟦️.ts";
import { resolveDocumentOpeningBindings, resolveDocumentOpeningTarget, type DocumentOpeningReference } from "../../🧭️opening/🟦️.ts";
import { readViteSEnv } from "../../🔐️identity-binding/🟦️.ts";
import { shellBrowserDocumentsV1 } from "../../../📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import { documentOpeningDeadlineMs } from "@semio-tech/framework/browser-bundle/child/schema";
import { canonicalSurfaceId } from "../../🔐️identity-binding/🟦️.ts";
import { SPACE_INDEX_DOCUMENT_ID } from "../../🧾️space-artifact-creation/🟦️.ts";
import type { OpenDocumentSessionTarget, OpenDocumentSession } from "../../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";
import type { useScopeState } from "../🔶️scope/🟦️.ts";
import type { ShellCoreAfterApplyHostEffects } from "../../⚡️host-effects/🟦️.ts";
import { hubActorConnectingTextV1, hubActorOfInstanceV1, hubActorSpawnedEntryV1, rebindSpawnedInstanceV1, reopenUnderHubActorV1, type HubActorReopeningV1 } from "../../🪪️hub-actor/🟦️.ts";
import { panelJsonFromState, parsePanelState } from "../../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import { archiveByteFileLinesV1 } from "../../📤️document-transfer-tabs/📦️archive-byte-references/🟦️.ts";
import { documentOpeningV1, openingCoversDocumentV1 } from "../../🛟️browser-recovery/🟦️.ts";

/** 🔹 Builds openDocument of useShellUriAndDocuments. */
export function useOpenDocument({ exportContent, resolveSyncTargetSession, loadedPlugins, ensureBackboneWorker, identityRef, hubEnv, openDocumentSessionsRef, browserActorUiByRuntimeKeyRef, retireBrowserActorUi, shellActorIdRef, socketActorReadyRef, postBrowserActorViewState, retireDocumentAttachment, spaceDirectoryHistoriesRef, directoryScopedOwnersRef, setSpaceArtifactCreationCatalog, setSpaceArtifactCreationCatalogUi, documentAttachmentLane, bindDocumentBackbone, dispatch, backboneWorkerRef, closeDocumentRef, openDocumentRef, sessionRef, activeToolId, activeUtilityByWindowId, extraWindowInstances, session, sealedInstancesRef, refreshUiRef, showTransientNoticeRef, uiLocaleRef, spawnedWorkspacesRef }: Pick<ReturnType<typeof useScopeState>, "resolveSyncTargetSession" | "loadedPlugins" | "ensureBackboneWorker" | "identityRef" | "hubEnv" | "openDocumentSessionsRef" | "browserActorUiByRuntimeKeyRef" | "retireBrowserActorUi" | "shellActorIdRef" | "socketActorReadyRef" | "postBrowserActorViewState" | "retireDocumentAttachment" | "spaceDirectoryHistoriesRef" | "directoryScopedOwnersRef" | "setSpaceArtifactCreationCatalog" | "setSpaceArtifactCreationCatalogUi" | "documentAttachmentLane" | "bindDocumentBackbone" | "dispatch" | "backboneWorkerRef" | "closeDocumentRef" | "openDocumentRef" | "sessionRef" | "activeToolId" | "activeUtilityByWindowId" | "extraWindowInstances" | "session"> & Pick<ShellCoreAfterApplyHostEffects, "sealedInstancesRef" | "refreshUiRef" | "showTransientNoticeRef" | "uiLocaleRef" | "spawnedWorkspacesRef"> & { readonly exportContent: () => void }) {
  const contentExportTarget = useRef({ resolveSyncTargetSession, exportContent });
  contentExportTarget.current = { resolveSyncTargetSession, exportContent };

  /** 🧵️ Opens this exact document and optional shared space in its captured plugin session.
   * Shared requests require a signed-in identity and carry only a requested surface; the worker
   * verifies the Hub plan and catalog assets before acquiring socket authority. Explicit bindings
   * are used by the manual persistence picker. Local documents never inherit the current route. */
  const openDocument = useCallback(
    async (ref: DocumentOpeningReference, bindings?: readonly PersistenceBinding[], target?: OpenDocumentSessionTarget): Promise<DocumentOpeningReceiptV1 | null> => {
      if (target?.current?.() === false) return null;
      const documentTarget = resolveDocumentOpeningTarget(target, resolveSyncTargetSession(), loadedPlugins);
      if (!documentTarget) return null;
      let targetSession = documentTarget.session;
      const { plugin } = documentTarget;
      const worker = ensureBackboneWorker();
      const resolvedBindings = bindings ?? resolveDocumentOpeningBindings(ref, {
        identity: identityRef.current,
        dataDir: hubEnv?.dataDir,
        browserStore: shellBrowserDocumentsV1(readViteSEnv("VITE_S_BROWSER_STORE"), hubEnv?.dataDir),
        surface: targetSession.app.dialect ? canonicalSurfaceId(targetSession.app.dialect, targetSession.app.role) : undefined,
      });
      const hubBinding = resolvedBindings.find((binding): binding is Extract<PersistenceBinding, { kind: "hub", dataClass: "persistedShared" }> => binding.kind === "hub");
      if (target?.expectedCatalogGenerationId !== undefined && hubBinding === undefined) return null;
      const creationMount = target?.expectedCatalogGenerationId === undefined ? null : createArtifactCreationCatalogMountV1(target.expectedCatalogGenerationId);
      const scope: DocumentScope | undefined = hubBinding === undefined ? undefined : { spaceId: hubBinding.spaceId, documentId: ref.documentId };
      const spaceIndexDocument = ref.documentId === SPACE_INDEX_DOCUMENT_ID;
      const workerBindings = spaceIndexDocument ? resolvedBindings.filter((binding) => binding.kind !== "hub") : resolvedBindings;
      const runtimeKey = scope === undefined ? ref.documentId : documentRuntimeKeyV1({ kind: "hub", dataClass: "persistedShared", ...scope });
      const openingAttempt = { clientInstanceId: crypto.randomUUID() };
      const { clientInstanceId } = openingAttempt;
      let resolveReady!: () => void, rejectReady!: (error: Error) => void;
      const ready = new Promise<void>((resolve, reject) => { resolveReady = resolve; rejectReady = reject; });
      void ready.catch(() => {});
      const persistToFolder = resolvedBindings.some((binding) => binding.kind === "folder" || (binding.kind === "browser" && binding.epoch !== undefined));
      if (openingCoversDocumentV1(resolvedBindings, target?.programHoldsDocument === true)) documentOpeningV1.loading(ref.documentId);
      const filling = new DocumentFillWatchV1();
      const persistence = new FolderArchivePersistenceV1(async () => {
        if (openDocumentSessionsRef.current.get(runtimeKey) !== entry) return;
        if (persistToFolder) {
          const capture = encodeBackboneWorkerRequest({ kind: "send", documentId: entry.documentId, clientInstanceId: entry.clientInstanceId, ...(entry.scope === undefined ? {} : { spaceId: entry.scope.spaceId }), message: { kind: "localDocumentArchiveCapture" } });
          worker.postMessage({ wire: capture }, [capture.buffer]);
        }
        const archive = await readOwnedDocumentArchiveV1(plugin, entry, runtimeKey, openDocumentSessionsRef.current).catch((error: unknown) => {
          if (persistToFolder) throw error;
          console.warn(`[os-shell] ${runtimeKey} could not be measured`, error);
          return null;
        });
        if (archive === null) return;
        const archiveBytes = encodeSavableArchiveV1(archive);
        const tooLarge = archiveBytes === null;
        if (tooLarge !== (entry.tooLarge === true)) {
          entry.tooLarge = tooLarge;
          if (entry.status !== undefined) dispatch({ type: "SET_SYNC_STATUS_FOR_DOCUMENT", documentId: runtimeKey, status: shownSyncStatusV1(entry.status, tooLarge, persistence.owing, persistence.stalled) });
          if (tooLarge) {
            const locale = uiLocaleRef.current;
            const canExport = () => {
              const target = contentExportTarget.current.resolveSyncTargetSession();
              return openDocumentSessionsRef.current.get(runtimeKey) === entry && target?.pluginId === entry.session.pluginId && target.instanceId === entry.session.instanceId && target.app.id === entry.session.app.id;
            };
            const action = naturalFileFormatV1(entry.session.app) === null ? undefined : documentContentExportV1(locale, canExport, () => contentExportTarget.current.exportContent());
            showTransientNoticeRef.current(`${saveFailureTextV1({ code: "document-too-large" }, locale)} ${documentTooLargeReasonV1(archiveExcessV1(archive)!, locale)}`, "error", "shell.document-too-large", action);
          }
        }
        if (archiveBytes === null) return;
        const percent = filling.due(archiveBytes.length);
        if (percent !== null) tellDocumentFillingV1(percent, () => openDocumentSessionsRef.current.get(runtimeKey) === entry && entry.tooLarge !== true, uiLocaleRef, showTransientNoticeRef);
        if (!persistToFolder) return "nothing";
        if (!storageLimitV1.storable(plugin, entry.session.instanceId, archiveBytes, documentSharingKeyV1(entry.persistenceBindings ?? [], entry.scope === undefined ? documentRuntimeKeyV1({ kind: "local", documentId: entry.documentId }) : runtimeKey))) return;
        const references = await archiveByteFileLinesV1(plugin, entry.session.app, entry.session.instanceId, archive, new AbortController().signal);
        if (openDocumentSessionsRef.current.get(runtimeKey) !== entry) return;
        const wire = encodeBackboneWorkerRequest({ kind: "send", documentId: entry.documentId, clientInstanceId: entry.clientInstanceId, ...(entry.scope === undefined ? {} : { spaceId: entry.scope.spaceId }), message: { kind: "localDocumentArchive", archive: archiveBytes, references } });
        worker.postMessage({ wire }, [wire.buffer]);
        return archiveBytes;
      });
      if (persistToFolder) persistence.suspend();
      const entry: OpenDocumentSession = { openingReference: { ...ref }, persistenceBindings: [...resolvedBindings], session: targetSession, plugin, documentId: ref.documentId, clientInstanceId, ...(scope === undefined ? {} : { scope }), port: null, pending: [], pendingBytes: 0, replacements: new LatestDocumentReplacementV1(), persistence, readBack: new FolderReadBackRouteV1<DocumentArchivePack>(persistence, target?.programHoldsDocument === true), creationMount, ready, resolveReady, rejectReady, cancel: new AbortController() };
      persistence.onOwing = () => {
        if (openDocumentSessionsRef.current.get(runtimeKey) === entry && entry.status !== undefined) dispatch({ type: "SET_SYNC_STATUS_FOR_DOCUMENT", documentId: runtimeKey, status: shownSyncStatusV1(entry.status, entry.tooLarge, persistence.owing, persistence.stalled) });
      };
      const parked = parkDocumentOpeningReplacementV1({ runtimeKey, plugin, instanceId: targetSession.instanceId, background: target?.background === true, predecessorClientInstanceId: target?.predecessorClientInstanceId }, openDocumentSessionsRef.current, entry);
      if (parked === null) return null;
      const predecessorActor = browserActorUiByRuntimeKeyRef.current.get(runtimeKey);
      if (predecessorActor !== undefined && predecessorActor.clientInstanceId !== clientInstanceId) {
        retireBrowserActorUi(runtimeKey, "browser-actor-action: opening parked");
      }
      const request: BackboneWorkerRequest = {
        kind: "open",
        actorIdentityGrant: {maximumItems:1024,maximumCopyBytes:65536,maximumCapacityBytes:65536,maximumReleaseBytes:65536,maximumDepth:64},
        clientInstanceId,
        documentId: ref.documentId,
        schema: ref.schema,
        bindings: workerBindings,
        watchExternal: true,
        actor: shellActorIdRef.current,
      };
      const expectsSocketActor = workerBindings.some((binding) => binding.kind === "hub");
      const socketActor = expectsSocketActor
        ? new Promise<string>((resolve, reject) => socketActorReadyRef.current.set(runtimeKey, { clientInstanceId, resolve, reject }))
        : null;
      void socketActor?.catch(() => {});
      const uri = `actor://${runtimeKey}`;
      const shown = targetSession;
      const published = sessionRef.current?.pluginId === shown.pluginId && sessionRef.current.instanceId === shown.instanceId;
      const program = { pluginId: shown.pluginId, appId: shown.app.id, instanceId: shown.instanceId };
      const spawnedEntry = () => {
        const host = sessionRef.current;
        return host ? hubActorSpawnedEntryV1(parsePanelState(host.viewState)?.spawnedApps ?? [], program) : undefined;
      };
      const spawned = published ? undefined : spawnedEntry();
      const onScreen = published || spawned !== undefined;
      const reopens = expectsSocketActor && (onScreen || target !== undefined);
      const sealed = reopens && onScreen && hubActorOfInstanceV1(plugin, shown.instanceId) === undefined;
      let reopening: HubActorReopeningV1 | null = null;
      const current = () => target?.current?.() !== false && openDocumentSessionsRef.current.get(runtimeKey) === entry && entry.creationMount?.current() !== false;
      const committed = await runDocumentOpeningAttemptV1({
        deadlineMs: documentOpeningDeadlineMs(),
        current,
        superseded: () => target?.current?.() === false || ![undefined, entry].includes(openDocumentSessionsRef.current.get(runtimeKey)),
        socket: async () => {
          if (sealed) {
            sealedInstancesRef.current.seal(plugin, shown.pluginId, shown.instanceId);
            showTransientNoticeRef.current(hubActorConnectingTextV1(uiLocaleRef.current), "info");
          }
          worker.postMessage({ wire: encodeBackboneWorkerRequest(request) });
          postBrowserActorViewState(worker, entry, targetSession);
          const actor = await socketActor;
          if (actor === null) return;
          entry.hubActor = actor;
          if (!reopens) return;
          reopening = await reopenUnderHubActorV1({
            handle: plugin,
            appId: shown.app.id,
            instanceId: shown.instanceId,
            current: () => current() && (!published || sessionRef.current?.instanceId === shown.instanceId) && (spawned === undefined || spawnedEntry() !== undefined),
            adopt: (instanceId) => {
              targetSession = { ...shown, instanceId };
              entry.session = targetSession;
              if (target !== undefined) Object.assign(target, { session: targetSession });
            },
            publish: async () => {
              if (spawned !== undefined) {
                if (spawnedEntry() === undefined) return;
                const { instanceId } = targetSession;
                spawnedWorkspacesRef.current.rekey({ id: spawned.id, ...program }, instanceId);
                dispatch({
                  type: "SET_SESSION",
                  value: (host) => {
                    const panel = host ? parsePanelState(host.viewState) : null;
                    return host && panel ? { ...host, viewState: { ...host.viewState, panelJson: panelJsonFromState({ ...panel, spawnedApps: [...rebindSpawnedInstanceV1(panel.spawnedApps, program, instanceId)] }) } } : host;
                  },
                });
                return;
              }
              if (!published || sessionRef.current?.instanceId !== shown.instanceId) return;
              dispatch({ type: "SET_SESSION", value: targetSession });
              await refreshUiRef.current?.(targetSession, { kind: "full" });
            },
            destroy: async (instanceId) => {
              await documentAttachmentLane(plugin, instanceId).drain();
              await plugin.destroyApp(instanceId);
            },
          }, actor);
          postBrowserActorViewState(worker, entry, targetSession);
        },
        retire: () => {
          const waiter = socketActorReadyRef.current.get(runtimeKey);
          if (waiter !== undefined && waiter.clientInstanceId === clientInstanceId) socketActorReadyRef.current.delete(runtimeKey);
        },
        close: () => {
          void reopening?.rollback().catch((error: unknown) => console.warn("[os-shell] hub actor reopening did not roll back", error));
          if (sealed) sealedInstancesRef.current.unseal(plugin, shown.pluginId, shown.instanceId);
          entry.creationMount?.close(new Error("document opening aborted"));
          entry.rejectReady(new Error("document opening aborted"));
          entry.replacements.invalidate();
          void entry.port?.retire().catch(() => {});
          const restored = settleDocumentOpeningReplacementV1(openDocumentSessionsRef.current, parked, false);
          const successorActor = browserActorUiByRuntimeKeyRef.current.get(runtimeKey);
          if (successorActor?.clientInstanceId === clientInstanceId) {
            retireBrowserActorUi(runtimeKey, "browser-actor-action: opening aborted");
          }
        },
        detach: () => retireDocumentAttachment(plugin, targetSession.instanceId, clientInstanceId),
        attach: async () => {
          if (hubBinding && scope) {
            if (scope.documentId === SPACE_INDEX_DOCUMENT_ID) {
              spaceDirectoryHistoriesRef.current.set(runtimeKey, new SpaceDirectoryHistoryV1(scope.spaceId));
              worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "directory-space-open", baseUrl: hubBinding.baseUrl, spaceId: scope.spaceId }) });
            } else {
              directoryScopedOwnersRef.current.set(runtimeKey, scope);
              worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "directory-scope-open", baseUrl: hubBinding.baseUrl, scope, since: 0 }) });
            }
            if (scope.documentId === SPACE_INDEX_DOCUMENT_ID && !target?.background) {
              setSpaceArtifactCreationCatalog(null);
              setSpaceArtifactCreationCatalogUi({ kind: "space-artifact-creation-catalog-status", clientInstanceId, spaceId: scope.spaceId, phase: "loading" });
              worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "space-artifact-creation-catalog-open", clientInstanceId, spaceId: scope.spaceId }) });
            }
          }
          if (hubBinding || entry.replacements.pending) {
            if (entry.creationMount === null) await entry.ready;
            else await entry.creationMount.attach(entry.ready);
          }
          else await documentAttachmentLane(plugin, targetSession.instanceId).attach(clientInstanceId, () => openDocumentSessionsRef.current.get(runtimeKey) === entry, async () => {
            if (entry.port === null || entry.port.closing) await bindDocumentBackbone(runtimeKey, entry);
          });
        },
        commit: () => {
          entry.creationMount = null;
          if (target?.background) return;
          dispatch({ type: "SET_SYNC_BACKBONE_URI", value: uri });
          dispatch({ type: "SET_SYNC_CARD_KIND", value: null });
        },
      });
      if (committed) {
        for (const [key, owner] of settleDocumentOpeningReplacementV1(openDocumentSessionsRef.current, parked, true)) {
          if (key === runtimeKey) {
            void owner.port?.retire().catch(() => {});
            void retireDocumentAttachment(owner.plugin, owner.session.instanceId, owner.clientInstanceId).catch((error) => undefined);
            backboneWorkerRef.current?.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "close", documentId: owner.documentId, clientInstanceId: owner.clientInstanceId, ...(owner.scope === undefined ? {} : { spaceId: owner.scope.spaceId }) }) });
            continue;
          }
          closeDocumentRef.current(key, owner.clientInstanceId);
        }
        await (reopening as HubActorReopeningV1 | null)?.commit();
      }
      return committed ? { committed: true, runtimeKey, clientInstanceId } : null;
    },
    [bindDocumentBackbone, documentAttachmentLane, ensureBackboneWorker, loadedPlugins, postBrowserActorViewState, resolveSyncTargetSession, hubEnv, retireDocumentAttachment, retireBrowserActorUi],
  );
  openDocumentRef.current = openDocument;

  useEffect(() => {
    const worker = backboneWorkerRef.current;
    if (worker === null) return;
    for (const entry of openDocumentSessionsRef.current.values()) {
      if (entry.scope === undefined) continue;
      const current = sessionRef.current;
      const targetSession = current?.pluginId === entry.session.pluginId && current.instanceId === entry.session.instanceId ? current : entry.session;
      postBrowserActorViewState(worker, entry, targetSession);
    }
  }, [activeToolId, activeUtilityByWindowId, extraWindowInstances, postBrowserActorViewState, session?.viewState]);
  return { openDocument };
}
