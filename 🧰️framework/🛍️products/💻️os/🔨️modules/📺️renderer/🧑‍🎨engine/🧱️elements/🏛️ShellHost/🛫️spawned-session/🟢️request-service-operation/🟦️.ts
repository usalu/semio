import { browserCommandHostIngressV1, commandHostIngressAvailableV1 } from "../../📨️program-invocation/required-host-ingress.ts";
import { browserInvocationDefinitionV1, browserMediaInvocationV1 } from "../../📨️program-invocation/download-negotiation.ts";
import { publishAcknowledgedInputV1, type ShellPublicationV1 } from "./publication.ts";
import { parsePanelState } from "../../../🛠️ShellHelpers/📌️panel/🟦️.ts";
/** 🟢️ The request service operation phase of useSpawnedSession. */
import { DOCUMENT_SERVICE_TOPIC_V1 } from "@semio-tech/framework/inference/service";
import { admitDocumentServiceWireDeclarationV1 } from "@semio-tech/framework/inference/service/io";
import { directorySessionAuthorityIsCurrentV1 } from "@semio-tech/framework/directory/session-refresh";
import { useCallback } from "../../../⚛️react-port/🟦️.ts";
import { type ActionInvocation, type CommandInvocation, type Effect, type HistoryPatch } from "@semio-tech/framework";
import { CLAIMED_DOWNLOAD_MARKER_PREFIX } from "@semio-tech/framework/actor/wire-turn";
import { decodePackWire } from "@semio-tech/framework/packs";
import { encodeBackboneWorkerRequest } from "@semio-tech/framework/backbone";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { CURRENT_BYTE_REFERENCE_CAPABILITY, RETAINED_BYTE_RANGE_ENCODING } from "@semio-tech/framework/browser-bundle/document-query";
import type { ViewModel } from "../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import { browserActorWindowConfigDispatchUiScopeV1 } from "../../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION } from "@semio-tech/framework/browser-bundle/action-handoff";
import { decodeBrowserActorHostEffectsV1, verifyBrowserActorPickerCustodyV1 } from "@semio-tech/framework/browser-bundle/action-handoff/publication";
import { InferencePortOpeningMailboxV1 } from "@semio-tech/framework/inference/opening";
import { browserActorProgramIsFocusedV1, browserActorProgramIsPublishedV1, browserActorSpawnedRowV1, browserDocumentActorIdentityV1, sameBrowserActorProgramV1 } from "./🪪️owner/🟦️.ts";
import { spawnedProgramViewStateV1 } from "../../🪟️spawned-program/🟦️.ts";
import type { BrowserActorActionResultV1, BrowserActorMountedDownloadRequestV1, SignedOriginalMediaInput, BrowserActorNaturalSourceStepV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import type { ShellCoreAfterContributionsAndRefresh } from "../../🔁️contributions-refresh/🟦️.ts";
import type { useDocumentServicesState } from "../🔶️document-services/🟦️.ts";

/** 🔵 Builds requestServiceOperation, directBrowserActorForSession, dispatchDirectBrowserActorCommand of useSpawnedSession. */
export function useRequestServiceOperationState({ documentServices, loadedPluginsRef, inferencePortOwnerRef, inferencePortOpeningRef, openDocumentSessionsRef, verifiedSessionAuthorityRef, identityRef, retiredSessionDocumentOwnersRef, inferencePortEpochRef, ensureBackboneWorker, inferencePortAuthorityRef, dispatch, browserActorUiByRuntimeKeyRef, shellStateRef, applyHistoryPatch, core }: Pick<ReturnType<typeof useDocumentServicesState>, "documentServices" | "loadedPluginsRef" | "inferencePortOwnerRef" | "inferencePortOpeningRef" | "openDocumentSessionsRef" | "verifiedSessionAuthorityRef" | "identityRef" | "retiredSessionDocumentOwnersRef" | "inferencePortEpochRef" | "ensureBackboneWorker" | "inferencePortAuthorityRef" | "dispatch" | "browserActorUiByRuntimeKeyRef" | "shellStateRef" | "applyHistoryPatch"> & { readonly core: ShellCoreAfterContributionsAndRefresh }) {
  const requestServiceOperation = useCallback(async (baseSession: ActiveSession, operation: Extract<Effect, { readonly requestServiceOperation: unknown }>["requestServiceOperation"], admit: () => boolean) => {
    if (!admit()) throw new Error("inference-opening: owner retired");
    if (operation.owner !== baseSession.pluginId) throw new Error("installed-service.foreign-owner");
    const presentations = documentServices.filter((entry) => entry.owner === operation.owner && entry.serviceId === operation.serviceId);
    if (presentations.length !== 1) throw new Error("installed-service.unavailable");
    const program = loadedPluginsRef.current.find((entry) => entry.handle.pluginId === baseSession.pluginId);
    const declarations = (program?.manifest.topicContributions ?? []).filter((entry) => entry.topic === DOCUMENT_SERVICE_TOPIC_V1).map((entry) => admitDocumentServiceWireDeclarationV1(operation.owner, entry.payload));
    if (declarations.filter((entry) => entry.serviceId === operation.serviceId).length !== 1) throw new Error("installed-service.unavailable");
    if (inferencePortOwnerRef.current !== null || inferencePortOpeningRef.current !== null) throw new Error("inference.capacity");
    const owners = [...openDocumentSessionsRef.current.entries()].filter(([, entry]) => entry.session.pluginId === baseSession.pluginId && entry.session.instanceId === baseSession.instanceId && entry.scope !== undefined);
    const owner = owners.length === 1 ? owners[0] : undefined;
    const scope = owner?.[1].scope;
    if (!owner || !scope) throw new Error("inference-proposal: exact document owner required");
    const authority = verifiedSessionAuthorityRef.current;
    if (!directorySessionAuthorityIsCurrentV1(authority, authority) || authority?.userId !== identityRef.current?.userId || retiredSessionDocumentOwnersRef.current.has(owner[1])) throw new Error("inference-proposal: authenticated authority required");
    if (inferencePortEpochRef.current === Number.MAX_SAFE_INTEGER) throw new Error("inference-proposal: epoch exhausted");
    const worker = ensureBackboneWorker();
    const operationEpoch = ++inferencePortEpochRef.current;
    const [runtimeKey] = owner;
    const mailbox = new InferencePortOpeningMailboxV1((request) => worker.postMessage({ wire: encodeBackboneWorkerRequest(request) }));
    const opening = { owner: { owner: operation.owner, serviceId: operation.serviceId, operationEpoch, runtimeKey, scope }, clientInstanceId: owner[1].clientInstanceId, sessionInstanceId: baseSession.instanceId, mailbox };
    inferencePortOpeningRef.current = opening;
    try {
      await mailbox.open({ kind: "service-operation", owner: operation.owner, serviceId: operation.serviceId, action: "open", operationEpoch, payload: { scope } });
      const entry = openDocumentSessionsRef.current.get(runtimeKey);
      if (inferencePortOpeningRef.current !== opening || entry?.clientInstanceId !== opening.clientInstanceId || entry.session.instanceId !== opening.sessionInstanceId || retiredSessionDocumentOwnersRef.current.has(entry) || !directorySessionAuthorityIsCurrentV1(authority, verifiedSessionAuthorityRef.current) || !admit()) throw new Error("inference-opening: owner retired");
      inferencePortOwnerRef.current = opening.owner;
      inferencePortAuthorityRef.current = authority;
      dispatch({ type: "OPEN_INFERENCE_PORT", runtimeKey, operationEpoch });
      worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "service-operation", owner: operation.owner, serviceId: operation.serviceId, action: operation.action, operationEpoch, payload: operation.payload }) });
    } catch (error) {
      worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "service-operation", owner: operation.owner, serviceId: operation.serviceId, action: "close", operationEpoch, payload: {} }) });
      throw error;
    } finally {
      if (inferencePortOpeningRef.current === opening) inferencePortOpeningRef.current = null;
      mailbox.close("inference-opening: settled");
    }
  }, [ensureBackboneWorker]);

  const directBrowserActorForSession = useCallback((baseSession: ActiveSession) => {
    const matches = [...openDocumentSessionsRef.current.entries()].filter(([, entry]) =>
      entry.scope !== undefined && sameBrowserActorProgramV1(entry.session, baseSession));
    if (matches.length > 1) throw new Error("action-owner-mismatch: ambiguous document owner");
    const match = matches[0];
    if (!match) return null;
    const [runtimeKey, entry] = match;
    if (retiredSessionDocumentOwnersRef.current.has(entry) || !browserActorProgramIsPublishedV1(shellStateRef.current.pluginRuntime.session, baseSession)) {
      throw new Error("action-owner-mismatch: signed document owner retired");
    }
    const retained = browserActorUiByRuntimeKeyRef.current.get(runtimeKey);
    const identity = browserDocumentActorIdentityV1(entry, retained);
    if (!retained || identity === null) throw new Error("action-catching-up: signed document actor is not ready");
    const row = shellStateRef.current.pluginRuntime.session;
    const spawnedId = row === null ? undefined : browserActorSpawnedRowV1(row, baseSession)?.id;
    const plugin = entry.plugin;
    const current = (): boolean => {
      const primary = shellStateRef.current.pluginRuntime.session;
      const live = browserActorUiByRuntimeKeyRef.current.get(runtimeKey);
      return openDocumentSessionsRef.current.get(runtimeKey) === entry && !retiredSessionDocumentOwnersRef.current.has(entry)
        && loadedPluginsRef.current.find(candidate => candidate.handle.pluginId === baseSession.pluginId)?.handle === plugin
        && sameBrowserActorProgramV1(entry.session, baseSession) && browserActorProgramIsPublishedV1(primary, baseSession)
        && (primary === null ? undefined : browserActorSpawnedRowV1(primary, baseSession)?.id) === spawnedId
        && live?.actions === retained.actions && browserDocumentActorIdentityV1(entry, live) === identity;
    };
    if (!current()) throw new Error("action-owner-mismatch: signed document owner retired");
    return { runtimeKey, retained, entry, identity, current };
  }, []);
  type Actor = NonNullable<ReturnType<typeof directBrowserActorForSession>>;

  const captureBrowserActorEffectOwner = useCallback((actor: Actor, inputSeq: number | null = null) => {
    const { entry, current, retained, identity } = actor;
    const captured = core.captureEffectOwner(entry.session, core.captureDialogOrigin(shellStateRef.current.pluginRuntime.session), inputSeq);
    return {
      ...captured,
      browserActor: {
        current,
        queryCurrentByteReference: async (payload: string, signal: AbortSignal) => {
          const store = retained.windows.get(identity.windowKindId);
          if (!current() || !store || signal.aborted) return undefined;
          const result = await retained.queries.query({
            spaceId: retained.scope.spaceId, documentId: retained.scope.documentId,
            clientInstanceId: retained.clientInstanceId, verifiedSurfaceId: retained.verifiedSurfaceId,
            activationGeneration: retained.activationGeneration, surfaceKey: identity.windowKindId,
            surfaceRevision: store.getRevisionSnapshot(),
          }, CURRENT_BYTE_REFERENCE_CAPABILITY, payload, signal);
          return current() && !signal.aborted && result?.outcome === "answered" ? result.answer : undefined;
        },
        takeSegmentedDownloadChunk: async (operationId: bigint) => {
          const store = retained.windows.get(identity.windowKindId);
          if (!current() || store === undefined) throw new Error("segmented-download-owner-retired");
          const chunk = await retained.actions.takeSegmentedDownloadChunk({
            scope: retained.scope,
            verifiedSurfaceId: retained.verifiedSurfaceId,
            activationGeneration: retained.activationGeneration,
            appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,
            instanceId: identity.instanceId,
            surfaceRevision: store.getRevisionSnapshot(),
          }, operationId);
          if (!current()) throw new Error("segmented-download-owner-retired");
          return chunk;
        },
        mountedDownloadStep: async (input: BrowserActorMountedDownloadRequestV1) => {
          const store = retained.windows.get(identity.windowKindId);
          if (!current() || store === undefined) throw new Error("claimed-download-owner-retired");
          const receipt = await retained.actions.mountedDownloadStep({
            scope: retained.scope,
            verifiedSurfaceId: retained.verifiedSurfaceId,
            activationGeneration: retained.activationGeneration,
            appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,
            instanceId: identity.instanceId,
            surfaceRevision: store.getRevisionSnapshot(),
          }, input);
          if (!current()) throw new Error("claimed-download-owner-retired");
          return receipt;
        },
        crossNaturalSource: async (step: BrowserActorNaturalSourceStepV1) => {
          const store = retained.windows.get(identity.windowKindId);
          if (!current() || store === undefined) throw new Error("natural-source.stale-owner");
          const result = await retained.actions.crossNaturalSource({ scope: retained.scope, verifiedSurfaceId: retained.verifiedSurfaceId, activationGeneration: retained.activationGeneration, appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, instanceId: identity.instanceId, surfaceRevision: store.getRevisionSnapshot() }, step);
          if (!current()) throw new Error("natural-source.stale-owner");
          return result;
        },
        crossOriginalMedia: async (input: SignedOriginalMediaInput) => {
          const store = retained.windows.get(identity.windowKindId);
          if (!current() || store === undefined) throw new Error("signed-original-media.stale-owner");
          const result = await retained.actions.crossOriginalMedia({ scope: retained.scope, verifiedSurfaceId: retained.verifiedSurfaceId, activationGeneration: retained.activationGeneration, appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, instanceId: identity.instanceId, surfaceRevision: store.getRevisionSnapshot() }, input);
          if (!current()) throw new Error("signed-original-media.stale-owner");
          return result;
        },
        refresh: (session: ActiveSession) => current() && browserActorProgramIsFocusedV1(shellStateRef.current.pluginRuntime.session, session)
          && core.postBrowserActorViewState(ensureBackboneWorker(), entry, session),
      },
    };
  }, [core.captureEffectOwner, core.captureDialogOrigin, core.postBrowserActorViewState, ensureBackboneWorker]);

  const publishBrowserActorResult = useCallback(async (actor: Actor, result: BrowserActorActionResultV1, effectOwner: ReturnType<typeof core.captureEffectOwner>, actionId?: string): Promise<ShellPublicationV1> => {
    const { entry, current } = actor;
    if (!current() || !core.isCurrentEffectOwner(effectOwner)) throw new Error("action-owner-mismatch: signed document owner retired");
    const effects = decodeBrowserActorHostEffectsV1(result.hostEffects);
    verifyBrowserActorPickerCustodyV1(result, effects);
    let accepted = true;
    for (const patch of result.historyPatches) {
      if (!core.isCurrentEffectOwner(effectOwner)) return "unavailable";
      if (!applyHistoryPatch(decodePackWire(Uint8Array.from(patch), "$.historyPatch") as HistoryPatch, false, { pluginId: entry.session.pluginId, instanceId: entry.session.instanceId })) accepted = false;
    }
    const primary = shellStateRef.current.pluginRuntime.session;
    if (!primary || !current()) return "unavailable";
    const source = entry.session;
    const binding = parsePanelState(primary.viewState)?.spawnedApps.find(candidate => candidate.pluginId === source.pluginId && candidate.appId === source.app.id && candidate.instanceId === source.instanceId);
    const workspace = binding ? core.spawnedWorkspacesRef.current.read(binding) : undefined;
    if (!sameBrowserActorProgramV1(primary, source) && !workspace) return "unavailable";
    const live = sameBrowserActorProgramV1(primary, source) ? primary : { ...source, viewState: spawnedProgramViewStateV1(primary.viewState, source.app, workspace!.activeModeId) };
    actor.retained.actions.watchClaimedDownload(result, ({ started, filename, mimeType, maximumBytes, retainedByteRangePlan }) => {
      if (!current() || !core.isCurrentEffectOwner(effectOwner)) return;
      const downloadMediaExport = retainedByteRangePlan === undefined
        ? { filename, mimeType, data: started.operationId, encoding: `${CLAIMED_DOWNLOAD_MARKER_PREFIX}${started.generation}:${maximumBytes}` }
        : { filename, mimeType, data: retainedByteRangePlan, encoding: RETAINED_BYTE_RANGE_ENCODING };
      void core.applyHostEffectsRef.current([{ downloadMediaExport }], live, undefined, effectOwner).catch(error => {
        if (current() && core.isCurrentEffectOwner(effectOwner)) console.error("Document actor download failed", error);
      });
    });
    const dirty = browserActorWindowConfigDispatchUiScopeV1(result, actionId);
    let publication: ShellPublicationV1 = effects.length > 0 || dirty.kind !== "none" ? "unavailable" : "applied";
    if (publication === "unavailable") await core.applyHostEffectsRef.current(effects, live, dirty, effectOwner, undefined, (observed) => { publication = observed; });
    return accepted ? publication : "unavailable";
  }, [applyHistoryPatch, core.isCurrentEffectOwner]);

  const dispatchDirectBrowserActorCommand = useCallback(async (
    actor: Actor,
    invocation: ActionInvocation | CommandInvocation,
    viewState: ViewModel,
    inputSeq: number | null = null,
    observeOperation = false,
  ) => {
    const { retained, entry, identity, current } = actor;
    if (!current() || core.sealedInstancesRef.current.sealed(entry.plugin, entry.session.pluginId, entry.session.instanceId)) throw new Error("action-owner-mismatch: signed document owner retired");
    if (!commandHostIngressAvailableV1(browserInvocationDefinitionV1(invocation, entry.session), browserCommandHostIngressV1(() => actor))) {
      throw Error("action-owner-mismatch: command.host-ingress-unavailable");
    }
    const effectOwner = captureBrowserActorEffectOwner(actor, inputSeq);
    const windowKindId = "windowKindId" in invocation.address ? invocation.address.windowKindId : typeof viewState.activeWindowKindId === "string" ? viewState.activeWindowKindId : identity.windowKindId;
    const store = retained.windows.get(windowKindId);
    if (store === undefined) throw new Error("action-catching-up: signed document window is unpainted");
    const release = core.sessionWorkRef.current.begin(entry.session.pluginId, entry.session.instanceId, "typed-operation");
    let result: BrowserActorActionResultV1;
    try {
      result = await retained.actions.dispatchCommand({
        scope: retained.scope,
        verifiedSurfaceId: retained.verifiedSurfaceId,
        activationGeneration: retained.activationGeneration,
        appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,
        instanceId: identity.instanceId,
        surfaceRevision: store.getRevisionSnapshot(),
      }, browserMediaInvocationV1(invocation, entry.session, {
          zip: typeof effectOwner.browserActor.queryCurrentByteReference === "function",
          byteRange: typeof effectOwner.browserActor.queryCurrentByteReference === "function" && typeof globalThis.indexedDB !== "undefined",
          mesh: typeof effectOwner.browserActor.crossOriginalMedia === "function" && typeof globalThis.indexedDB !== "undefined",
        }), viewState, observeOperation, true);
    } finally {
      release();
    }
    await publishAcknowledgedInputV1(retained.actions, result, () =>
      publishBrowserActorResult(actor, result, effectOwner, "actionId" in invocation.address ? invocation.address.actionId : undefined));
    return result;
  }, [captureBrowserActorEffectOwner, publishBrowserActorResult]);
  return { requestServiceOperation, directBrowserActorForSession, dispatchDirectBrowserActorCommand, captureBrowserActorEffectOwner, publishBrowserActorResult };
}
