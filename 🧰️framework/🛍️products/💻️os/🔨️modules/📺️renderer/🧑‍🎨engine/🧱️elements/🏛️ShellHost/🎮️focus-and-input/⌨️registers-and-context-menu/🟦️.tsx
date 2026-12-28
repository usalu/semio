/** ⌨️ The utility and tool registers, the introduction callbacks, the browser actor view state and the context menu of the focus and input hook. */
import { createRetainedLifetimeV1 } from "./lifetime.ts";
import { selectCommandWindowV1 } from "./🪟️command-focus/🟦️.ts";
import { programInputsV1, spawnedProgramViewStateV1, guestWindowIdV1, spawnedIdOfWindowInstanceV1, windowProgramGoneV1 } from "../../🪟️spawned-program/🟦️.ts";
import { shellDialogSessionIsCurrentV1, shellDialogSessionKeyV1 } from "../../🗨️dialog-origin/🟦️.ts";
import { type DocumentOpeningReceiptV1 } from "../../🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
import { resolveRuntimeKeyV1 } from "../../🗄️shell-uri-documents/🔑️runtime-key/🟦️.ts";
import { TutorialDriveV1 } from "../../🗨️dialog-origin/🎥️tutorial/🟦️.ts";
import { useCallback, useEffect, useMemo, useRef } from "../../../⚛️react-port/🟦️.ts";
import { revealCommandFormV1 } from "../../🔎️command-bar/👀️form-reveal/🟦️.ts";
import { type ContextMenuItemSpec, type IntroductionInteraction, parseResolvedPluginViewState, type PluginContextMenuRequest, type PluginSourceEvent, retireContributorInstances, hostArmedViewContext, panelViewContext } from "@semio-tech/framework";
import { encodeBackboneWorkerRequest } from "@semio-tech/framework/backbone";
import { type LocalInteractionState } from "@semio-tech/framework/replication";
import { CELEBRATE_STAMP_DURATION_MS, celebrateAllElements, celebrateElements, elementIdSelector, writeStoredIntroductionSeen } from "@semio-tech/ui-react";
import type { WindowLayoutNode } from "@semio-tech/ui-layout";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import type { ViewModel } from "../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import { leftoverWorldWindowOverlayV1, publishLeftoverWorldSelectionV1 } from "../../../🌐️World3dHost/🔗️instance-selection/🟦️.ts";
import { pluginAvailabilityRouteV1 } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { sessionWindowInstances } from "../../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { createLatestAsyncDispatcher } from "../../../🛠️ShellHelpers/🛑️extension-io/🟦️.ts";
import { shellLabel } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { type PluginWasmHandle } from "../../../🔌️PluginRuntime/🟦️.tsx";
import { TutorialRecorder } from "../../🎬️tutorial-recorder/🟦️.tsx";
import { pluginSourceActionsV1 } from "../../../🛠️ShellHelpers/🧩️extension-lifecycle/🟦️.ts";
import { sameGroupSourceUrlV1 } from "../../🚀️plugin-lifecycle/group-entries.ts";
import { captureProgramRetirementOwnersV1 } from "../../🚪️program-retirement/🟦️.ts";
import { hasRequiredPluginDependent, localPluginDependencyNodes } from "../../🚀️plugin-lifecycle/candidate-dependencies.ts";
import { onPluginHandleWorkIdleV1, pluginHandleHasActiveWorkV1 } from "../../../🔌️PluginRuntime/🧩️module-loader/activity.ts";
import { pluginInstallConcurrency } from "../../🔌️extension-runtime/🟦️.ts";
import type { ShellCoreAfterPluginLifecycle } from "../../🚀️plugin-lifecycle/🟦️.ts";
import type { OpenDocumentSession } from "../../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";
import type { useFocusedProgramAndIntroductionState } from "../🎯️focused-program-and-introduction/🟦️.tsx";
import type { LocalDocumentOwnerV1 } from "../../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import type { LocalSourceRevisionV1, SourceRevisionObservationV1 } from "../../../🛠️ShellHelpers/📝️source-revision/🟦️.ts";
import { readSourceRevisionV1 } from "../../../🛠️ShellHelpers/📝️source-revision/observation.ts";

type LocalInteractionObservation = Readonly<{ plugin: PluginWasmHandle; instanceId: number; owner: LocalDocumentOwnerV1; source: LocalSourceRevisionV1; revision: SourceRevisionObservationV1 }>;

/** 🧰 Builds the utility and tool register cells, the local interaction publishers and the introduction callbacks. */
export function useUtilityAndToolRegisters({ toolRegisters, utilityRegisterCell, bumpRegisterRevision, activeUtilityByWindowIdRef, dispatch, toolRegisterRef, activeToolIdRef, focusedToolMeasuresByToolId, activeWindowId, actionPaneExpandedByWindowId, actionPaneStagedArgsByKey, introductionStepIndex, introductionCompletedInteractions, tutorialPlaying, tutorialRecording, shellState, core, overlayDialog, isCurrentDialogOrigin, closeOwnedDialog, session, sessionRef, loadedPluginsRef, localInteraction, dropForRetiredInstance, loadedPlugins, scope, dismissedIntroductionAppIdsRef, persistIntroductionSeen, introductionSeenKey, activeIntroductionRef, expandedCommandId, commandStagedArgsByCommandId, uiLocale, uiTerminology, identityRef, extraWindowInstancesRef }: Pick<ReturnType<typeof useFocusedProgramAndIntroductionState>, "utilityRegisterCell" | "bumpRegisterRevision" | "activeUtilityByWindowIdRef" | "dispatch" | "toolRegisters" | "toolRegisterRef" | "activeToolIdRef" | "focusedToolMeasuresByToolId" | "activeWindowId" | "actionPaneExpandedByWindowId" | "actionPaneStagedArgsByKey" | "introductionStepIndex" | "introductionCompletedInteractions" | "tutorialPlaying" | "tutorialRecording" | "shellState" | "overlayDialog" | "isCurrentDialogOrigin" | "closeOwnedDialog" | "session" | "sessionRef" | "loadedPluginsRef" | "localInteraction" | "dropForRetiredInstance" | "loadedPlugins" | "scope" | "dismissedIntroductionAppIdsRef" | "persistIntroductionSeen" | "introductionSeenKey" | "activeIntroductionRef" | "expandedCommandId" | "commandStagedArgsByCommandId" | "uiLocale" | "uiTerminology" | "identityRef" | "extraWindowInstancesRef"> & { readonly core: ShellCoreAfterPluginLifecycle }) {
  //#endregion 🎯️InputLedger
  /** 🧰️ Dispatch + sync the ref immediately — `refreshUi` reads the ref before the next render, so a
   * bare `dispatch(SET_ACTIVE_UTILITY)` alone leaves the map stale and the gumball never appears. */
  const writeUtilityRegister = useCallback((windowId: string, utilityId: string | null, expectedGeneration: number | null) => {
    const write = utilityRegisterCell(windowId).write(utilityId, expectedGeneration);
    if (write.kind === "refused") return write;
    bumpRegisterRevision();
    activeUtilityByWindowIdRef.current = { ...activeUtilityByWindowIdRef.current, [windowId]: utilityId };
    dispatch({ type: "SET_ACTIVE_UTILITY", windowId, utilityId });
    const prior = leftoverWorldWindowOverlayV1(windowId, scope.rootRef);
    publishLeftoverWorldSelectionV1(
      {
        ids: prior?.ids ?? [],
        hoveredId: prior?.hoveredId ?? null,
        hoveredDomain: prior?.hoveredDomain,
        gumballActive: prior?.gumballActive ?? false,
        gumballAnchorId: prior?.gumballAnchorId ?? null,
        activeUtility: utilityId,
        activeToolId: prior?.activeToolId ?? null,
      },
      { kind: "window", windowId },
      scope.rootRef,
    );
    return write;
  }, [scope.rootRef, utilityRegisterCell]);
  /** 🛠️ The tool register's compare-and-set twin of {@link writeUtilityRegister}: the ref `refreshUi`
   * reads and the store slice move together, and only when the write is admitted. */
  const writeToolRegister = useCallback((toolId: string | null, expectedGeneration: number | null, cell = toolRegisterRef.current) => {
    const write = cell.write(toolId, expectedGeneration);
    if (write.kind === "refused") return write;
    bumpRegisterRevision();
    if (cell !== toolRegisterRef.current) return write;
    activeToolIdRef.current = toolId;
    dispatch({ type: "SET_ACTIVE_TOOL", toolId });
    return write;
  }, []);
  /** 🛠️ The tool generation a shell-owned tool control stamps onto its `setActiveTool` press. */
  const toolGeneration = useCallback((): number => toolRegisterRef.current.read().generation, []);
  const toolMeasuresByToolIdRef = useRef(focusedToolMeasuresByToolId);
  toolMeasuresByToolIdRef.current = focusedToolMeasuresByToolId;
  const activeWindowIdRef = useRef(activeWindowId);
  activeWindowIdRef.current = activeWindowId;
  /** 🪟️ The layout the dock is actually rendering — the ONLY honest answer to "which windows does the
   * active mode mount", which is what scopes an app-wide chord to a window that exists right now.
   * Assigned from `effectiveModeLayout` further down (a `useMemo` declared after the keyboard loop). */
  const effectiveModeLayoutRef = useRef<WindowLayoutNode | null>(null);
  const actionPaneExpandedByWindowIdRef = useRef(actionPaneExpandedByWindowId);
  actionPaneExpandedByWindowIdRef.current = actionPaneExpandedByWindowId;
  const actionPaneStagedArgsByKeyRef = useRef(actionPaneStagedArgsByKey);
  actionPaneStagedArgsByKeyRef.current = actionPaneStagedArgsByKey;
  const introductionStepIndexRef = useRef(introductionStepIndex);
  introductionStepIndexRef.current = introductionStepIndex;
  const introductionCompletedInteractionsRef = useRef(introductionCompletedInteractions);
  introductionCompletedInteractionsRef.current = introductionCompletedInteractions;

  const startTutorialRef = useRef<(tutorialId: string) => void>(() => {});
  const stopTutorialRef = useRef<() => void>(() => {});
  const toggleTutorialRecordingRef = useRef<() => void>(() => {});
  /** 🧲️ True for the duration of any director/seek/converge-driven dispatch — `onAction`'s deviation
   * check below skips setting `deviated`/auto-pausing for anything stamped while this is true, mirroring
   * how the introduction mechanism's own interception distinguishes shell-originated from user-originated
   * activity. Never read during render, only inside event callbacks — a plain mutable ref is correct. */
  const tutorialDrivenRef = useRef(new TutorialDriveV1());
  const tutorialPlayingRef = useRef(tutorialPlaying);
  tutorialPlayingRef.current = tutorialPlaying;
  const tutorialRecordingRef = useRef(tutorialRecording);
  tutorialRecordingRef.current = tutorialRecording;
  /** ⏺️ Non-null while armed — mutated by `toggleTutorialRecording` (defined in the TutorialOrchestration block below), read/appended-to by `onAction`'s recorder tap right below. */
  const tutorialRecorderRef = useRef<TutorialRecorder | null>(null);
  const tutorialRecorderStartingRef = useRef(false);
  const shellStateRef = useRef(shellState);
  core.shellStateRef = shellStateRef;
  shellStateRef.current = shellState;
  useEffect(() => {
    if (overlayDialog !== null && !isCurrentDialogOrigin(overlayDialog.origin)) closeOwnedDialog(overlayDialog.openingId);
  }, [overlayDialog, session, closeOwnedDialog, isCurrentDialogOrigin]);
  const sourceRevisions = core.localSourceRevisions;
  const sourceOwnerRef = core.localSourceOwnerRef;
  const sourcePluginsRef = useRef<readonly PluginWasmHandle[]>([]);
  useEffect(() => {
    const current = new Set(loadedPlugins.map(entry => entry.handle));
    for (const plugin of sourcePluginsRef.current) if (!current.has(plugin)) sourceRevisions.retirePlugin(plugin);
    sourcePluginsRef.current = [...current];
  }, [loadedPlugins, sourceRevisions]);
  const beginLocalInteraction = useCallback((plugin: PluginWasmHandle, instanceId: number): LocalInteractionObservation | null => {
    const active = sessionRef.current;
    const currentPlugin = loadedPluginsRef.current.find((entry) => entry.handle.pluginId === active?.pluginId)?.handle;
    const owner = sourceOwnerRef.current;
    if (!active || active.instanceId !== instanceId || currentPlugin !== plugin || !owner?.active || owner.identity.pluginId !== active.pluginId || owner.identity.appId !== active.app.id || owner.identity.sessionInstanceId !== instanceId) return null;
    const sourceRevision = sourceRevisions.acquire(owner, plugin);
    if (sourceRevision === null) return null;
    const revision = sourceRevision.begin(owner, plugin);
    return revision === null ? null : { plugin, instanceId, owner, source: sourceRevision, revision };
  }, []);
  const readLocalInteraction = useCallback(async ({ plugin, instanceId, owner, source, revision }: LocalInteractionObservation): Promise<LocalInteractionState | null> => {
    return readSourceRevisionV1({
      source,
      observation: revision,
      capture: signal => plugin.readLocalInteraction(instanceId, signal),
      current: () => {
        const active = sessionRef.current;
        const currentPlugin = loadedPluginsRef.current.find(entry => entry.handle.pluginId === active?.pluginId)?.handle;
        return active?.instanceId === instanceId && currentPlugin === plugin && sourceOwnerRef.current === owner && owner.active;
      },
      accept: state => localInteraction.observe({ ...state, hover: localInteraction.get().hover }),
    });
  }, []);
  const publishLocalInteraction = useCallback((plugin: PluginWasmHandle, instanceId: number): Promise<LocalInteractionState | null> => {
    const observation = beginLocalInteraction(plugin, instanceId);
    return observation === null ? Promise.resolve(null) : readLocalInteraction(observation);
  }, [beginLocalInteraction, readLocalInteraction]);
  const observeLocalInteraction = useMemo(
    () => {
      const dispatch = createLatestAsyncDispatcher((observation: LocalInteractionObservation) => readLocalInteraction(observation).catch((error) => {
        dropForRetiredInstance({ pluginId: observation.plugin.pluginId, instanceId: observation.instanceId }, "local interaction observation", error);
      }));
      return ({ plugin, instanceId }: { readonly plugin: PluginWasmHandle; readonly instanceId: number }) => {
        const observation = beginLocalInteraction(plugin, instanceId);
        if (observation !== null) dispatch(observation);
      };
    },
    [dropForRetiredInstance, beginLocalInteraction, readLocalInteraction],
  );
  useEffect(() => {
    const refresh = (plugin: PluginWasmHandle, instanceId: number) => observeLocalInteraction({ plugin, instanceId });
    core.localSourceRefreshRef.current = refresh;
    return () => {
      if (core.localSourceRefreshRef.current === refresh) core.localSourceRefreshRef.current = () => {};
    };
  }, [observeLocalInteraction, core.localSourceRefreshRef]);

  /** 🎓️ Ends the active introduction — records the answer for this shell session (see
   * {@link dismissedIntroductionAppIdsRef}), persists the device-local seen flag when configured, and on
   * successful completion (Done / last interaction) fires the tour-finale {@link celebrateAllElements}
   * stamp across every mounted UI element. Skip/escape passes `completed: false` and does not celebrate. */
  const dismissIntroduction = useCallback(
    (completed: boolean) => {
      if (completed && scope.rootRef.current) celebrateAllElements(CELEBRATE_STAMP_DURATION_MS, scope.rootRef.current);
      const appId = sessionRef.current?.app.id;
      if (appId) dismissedIntroductionAppIdsRef.current.add(appId);
      dispatch({ type: "SET_INTRODUCTION_STEP", value: null });
      if (persistIntroductionSeen) writeStoredIntroductionSeen(scope.storage, introductionSeenKey);
    },
    [introductionSeenKey, persistIntroductionSeen],
  );

  /** 🎓️ Shared step-complete path: fires once every interaction-gated step's `interactions` are all done
   * (via `completeIntroductionInteraction` below), celebrating `introduce` on top of each interaction's
   * own celebration, then advances or finishes the tour. Finishing the last step celebrates every UI
   * element via {@link dismissIntroduction}(true) instead of only the introduce target. `celebrateOverride`
   * (threaded through from `completeIntroductionInteraction`) narrows this to the one element responsible
   * for the just-completed interaction — e.g. the specific 3D window pane that was orbited — instead of
   * every element aliased to the step's `introduce` kind (every open pane of that window kind). */
  const advanceIntroductionByDoing = useCallback(
    (celebrateOverride?: string) => {
      const stepIndex = introductionStepIndexRef.current;
      const introduction = activeIntroductionRef.current;
      if (stepIndex == null || !introduction) return;
      const step = introduction.steps[stepIndex];
      if (stepIndex >= introduction.steps.length - 1) {
        dismissIntroduction(true);
        return;
      }
      const celebrateId = celebrateOverride ?? step?.introduce;
      if (step && (step.interactions ?? []).length > 0 && celebrateId && scope.rootRef.current) celebrateElements(elementIdSelector(celebrateId), CELEBRATE_STAMP_DURATION_MS, scope.rootRef.current);
      dispatch({ type: "SET_INTRODUCTION_STEP", value: stepIndex + 1 });
    },
    [dismissIntroduction],
  );

  /** ✅️ Completes the first not-yet-done interaction of the active step matching `matches` (respecting
   * `step.ordered` — only the next in-order interaction may complete), celebrates its target element, and
   * advances the step once every interaction is done. Mirrors the wgpu shell's
   * `chrome_tour_complete_interaction`. `celebrateOverride` — passed by callers that know exactly which
   * DOM element caused the completion (e.g. the gesture intercept knows the one window pane that was
   * actually orbited) — takes precedence over `interaction.celebrate ?? step.introduce`. Without it, a
   * window-kind `introduce`/`celebrate` id would celebrate every pane aliased to that kind, not just the
   * one that completed the interaction. */
  const completeIntroductionInteraction = useCallback(
    (matches: (interaction: IntroductionInteraction) => boolean, celebrateOverride?: string) => {
      const stepIndex = introductionStepIndexRef.current;
      const introduction = activeIntroductionRef.current;
      if (stepIndex == null || !introduction) return;
      const step = introduction.steps[stepIndex];
      if (!step || (step.interactions ?? []).length === 0) return;
      const completed = introductionCompletedInteractionsRef.current;
      const interactions = step.interactions ?? [];
      const index = interactions.findIndex((interaction, i) => !completed.includes(i) && matches(interaction));
      if (index < 0) return;
      if (step.ordered && index !== completed.length) return;
      const interaction=interactions[index];if(!interaction)return;
      const celebrateId = celebrateOverride ?? interaction.celebrate ?? step.introduce;
      if (celebrateId && scope.rootRef.current) celebrateElements(elementIdSelector(celebrateId), CELEBRATE_STAMP_DURATION_MS, scope.rootRef.current);
      introductionCompletedInteractionsRef.current = [...completed, index];
      dispatch({ type: "COMPLETE_INTRODUCTION_INTERACTION", index });
      if (introductionCompletedInteractionsRef.current.length >= interactions.length) advanceIntroductionByDoing(celebrateOverride);
    },
    [advanceIntroductionByDoing],
  );
  const expandedCommandIdRef = useRef(expandedCommandId);
  expandedCommandIdRef.current = expandedCommandId;
  useEffect(() => (expandedCommandId ? revealCommandFormV1(document) : undefined), [expandedCommandId]);
  const commandStagedArgsByCommandIdRef = useRef(commandStagedArgsByCommandId);
  commandStagedArgsByCommandIdRef.current = commandStagedArgsByCommandId;
  const pendingDocumentOpeningPublicationRef = useRef<Readonly<{ receipt: DocumentOpeningReceiptV1; plugin: PluginWasmHandle; session: ActiveSession }> | null>(null);

  const resolvedTargetViewState = useCallback(
    (targetSession: ActiveSession, commandFocus = false) => {
      const app = targetSession.app;
      const currentTarget = shellDialogSessionIsCurrentV1(targetSession, sessionRef.current);
      const spawned = currentTarget ? undefined : core.spawnedAppsRef.current.find(entry => entry.pluginId === targetSession.pluginId && entry.appId === app.id && entry.instanceId === targetSession.instanceId);
      const workspace = spawned ? core.spawnedWorkspacesRef.current.read(spawned) : undefined;
      const windowInstances = spawned ? workspace?.windows ?? [] : sessionWindowInstances(app, currentTarget ? extraWindowInstancesRef.current : []);
      const focused = activeWindowIdRef.current;
      const spawnedIds = core.spawnedAppsRef.current.map(entry => entry.id);
      const commandWindow = focused && !windowProgramGoneV1(focused, spawnedIds) && (currentTarget || spawned)
        ? selectCommandWindowV1(guestWindowIdV1(focused, spawnedIds), spawnedIdOfWindowInstanceV1(focused, spawnedIds), currentTarget ? null : spawned!.id, windowInstances.map(instance => instance.id))
        : undefined;
      const owner = currentTarget || spawned ? { pluginId: targetSession.pluginId, appId: app.id, instanceId: targetSession.instanceId, spawnedId: spawned?.id ?? null } : null;
      const windowId = commandFocus ? commandWindow : targetSession.viewState.windowId;
      const addressed = windowInstances.find(window => window.id === windowId);
      return parseResolvedPluginViewState({
        ...targetSession.viewState,
        windowId: addressed?.id,
        activeWindowKindId: addressed?.windowKindId,
        focusedWindowId: commandWindow,
        ...(workspace ? { activeModeId: workspace.activeModeId } : {}),
        locale: uiLocale,
        terminology: uiTerminology,
        sessionIdentity: identityRef.current ? { userId: identityRef.current.userId, displayName: identityRef.current.displayName } : undefined,
        windowInstances: windowInstances.map(({ id, windowKindId }) => ({ id, windowKindId })),
        ...programInputsV1(owner, windowInstances, toolRegisters, activeUtilityByWindowIdRef.current, addressed?.id),
      });
    },
    [toolRegisters, uiLocale, uiTerminology],
  );
  return { resolvedTargetViewState, pendingDocumentOpeningPublicationRef, activeWindowIdRef, writeUtilityRegister, writeToolRegister, toolGeneration, toolMeasuresByToolIdRef, effectiveModeLayoutRef, actionPaneExpandedByWindowIdRef, actionPaneStagedArgsByKeyRef, startTutorialRef, stopTutorialRef, toggleTutorialRecordingRef, tutorialDrivenRef, tutorialPlayingRef, tutorialRecordingRef, tutorialRecorderRef, tutorialRecorderStartingRef, publishLocalInteraction, observeLocalInteraction, dismissIntroduction, completeIntroductionInteraction, expandedCommandIdRef, commandStagedArgsByCommandIdRef };
}

/** 🪟 Posts the browser actor view state, runs the focus and input effects and builds the context menu request. */
export function useBrowserActorViewAndContextMenu({ extensionRegistry, pluginModuleUrlByIdRef, pluginOpInFlightRef, suppressedPluginIdsRef, resolvedTargetViewState, pendingDocumentOpeningPublicationRef, openDocumentSessionsRef, session, dispatch, panel, hostMode, backboneWorkerRef, spaceArtifactCreationOwnersRef, closeDocumentRef, browserActorUiByRuntimeKeyRef, backboneWorkerStreamsDetachRef, extensionFetchAbortRef, segmentedDownloadAbortRef, hubSessionPortRef, backgroundSpaceIndexSessionsRef, documentAttachmentLanesRef, directoryHomeOwnerRef, retireDirectoryHomeOwner, directoryHomeRetirementRef, sessionRef, loadedPluginsRef, spawnedAppsRef, contributorPassesRef, externalSlotNodesRef, contributorInstancesRef, scope, primaryPluginId, installPlugin, registry, pluginArtifactRebuiltAtRef, reloadPlugin, uninstallPlugin, pluginSource, loadedPlugins }: Pick<ReturnType<typeof useUtilityAndToolRegisters>, "resolvedTargetViewState" | "pendingDocumentOpeningPublicationRef"> & Pick<ShellCoreAfterPluginLifecycle, "extensionRegistry" | "pluginModuleUrlByIdRef" | "pluginOpInFlightRef" | "suppressedPluginIdsRef"> & Pick<ReturnType<typeof useFocusedProgramAndIntroductionState>, "openDocumentSessionsRef" | "session" | "dispatch" | "panel" | "hostMode" | "backboneWorkerRef" | "spaceArtifactCreationOwnersRef" | "closeDocumentRef" | "browserActorUiByRuntimeKeyRef" | "backboneWorkerStreamsDetachRef" | "extensionFetchAbortRef" | "segmentedDownloadAbortRef" | "hubSessionPortRef" | "backgroundSpaceIndexSessionsRef" | "documentAttachmentLanesRef" | "directoryHomeOwnerRef" | "retireDirectoryHomeOwner" | "directoryHomeRetirementRef" | "sessionRef" | "loadedPluginsRef" | "spawnedAppsRef" | "contributorPassesRef" | "externalSlotNodesRef" | "contributorInstancesRef" | "scope" | "primaryPluginId" | "installPlugin" | "registry" | "pluginArtifactRebuiltAtRef" | "reloadPlugin" | "uninstallPlugin" | "pluginSource" | "loadedPlugins">) {
  const postBrowserActorViewState = useCallback(
    (worker: Worker, entry: OpenDocumentSession, targetSession: ActiveSession = entry.session) => {
      if (entry.scope === undefined) return false;
      worker.postMessage({
        wire: encodeBackboneWorkerRequest({
          kind: "browser-actor-view-state",
          clientInstanceId: entry.clientInstanceId,
          scope: entry.scope,
          viewState: resolvedTargetViewState(targetSession),
        }),
      });
      return true;
    },
    [resolvedTargetViewState],
  );

  const sessionIdentity = shellDialogSessionKeyV1(session);
  useEffect(() => {
    const pending = pendingDocumentOpeningPublicationRef.current;
    pendingDocumentOpeningPublicationRef.current = null;
    const entry = pending === null ? undefined : openDocumentSessionsRef.current.get(pending.receipt.runtimeKey);
    const retainedRuntimeKey = pending !== null
      && entry?.clientInstanceId === pending.receipt.clientInstanceId
      && entry.plugin === pending.plugin
      && shellDialogSessionIsCurrentV1(pending.session, session)
      ? pending.receipt.runtimeKey
      : null;
    const spawned = hostMode ? panel?.spawnedApps.find((candidate) => candidate.id === panel.activeSpawnedId) : undefined;
    const runtimeKey = spawned === undefined ? retainedRuntimeKey : resolveRuntimeKeyV1(openDocumentSessionsRef.current, spawned);
    dispatch({ type: "SET_SYNC_BACKBONE_URI", value: runtimeKey === null ? null : `actor://${runtimeKey}` });
    dispatch({ type: "SET_SYNC_CARD_KIND", value: null });
  }, [panel?.activeSpawnedId, sessionIdentity, hostMode]);

  const retireShellRef = useRef<() => void>(() => {});
  retireShellRef.current = () => {
      const worker = backboneWorkerRef.current;
      for (const owner of spaceArtifactCreationOwnersRef.current.values()) {
        worker?.postMessage({ wire: encodeBackboneWorkerRequest({ kind: "space-artifact-create-cancel", requestId: owner.requestId, spaceId: owner.spaceId }) });
      }
      spaceArtifactCreationOwnersRef.current.clear();
      for (const [runtimeKey, entry] of openDocumentSessionsRef.current) closeDocumentRef.current(runtimeKey, entry.clientInstanceId);
      for (const retained of browserActorUiByRuntimeKeyRef.current.values()) { retained.actions.close("browser-actor-action: Shell unmounted"); retained.queries.close(); }
      browserActorUiByRuntimeKeyRef.current.clear();
      worker?.terminate();
      backboneWorkerRef.current = null;
      backboneWorkerStreamsDetachRef.current?.();
      backboneWorkerStreamsDetachRef.current = null;
      extensionFetchAbortRef.current.abort();
      segmentedDownloadAbortRef.current.abort(new Error("segmented-download-shell-unmounted"));
      hubSessionPortRef.current?.close();
      hubSessionPortRef.current = null;
      const retirements: Promise<unknown>[] = [];
      retirements.push(backgroundSpaceIndexSessionsRef.current.close());
      const destroyDetachedApp = async (plugin: PluginWasmHandle, instanceId: number) => {
        await documentAttachmentLanesRef.current.get(plugin)?.get(instanceId)?.drain();
        await plugin.destroyApp(instanceId);
      };
      const directoryHomeOwner = directoryHomeOwnerRef.current;
      directoryHomeOwnerRef.current = null;
      if (directoryHomeOwner) {
        const worker = backboneWorkerRef.current;
        retirements.push(retireDirectoryHomeOwner(directoryHomeOwner, worker));
      } else if (directoryHomeRetirementRef.current) {
        retirements.push(directoryHomeRetirementRef.current.promise);
      }
      const primary = sessionRef.current;
      if (primary) {
        const plugin = loadedPluginsRef.current.find((entry) => entry.handle.pluginId === primary.pluginId)?.handle;
        if (plugin) retirements.push(destroyDetachedApp(plugin, primary.instanceId).catch(() => {}));
      }
      for (const spawned of spawnedAppsRef.current) {
        const plugin = loadedPluginsRef.current.find((entry) => entry.handle.pluginId === spawned.pluginId)?.handle;
        if (plugin) retirements.push(destroyDetachedApp(plugin, spawned.instanceId).catch(() => {}));
      }
      contributorPassesRef.current.clear();
      externalSlotNodesRef.current.clear();
      retirements.push(retireContributorInstances(contributorInstancesRef.current));
      const handles = loadedPluginsRef.current.map((entry) => entry.handle);
      void Promise.allSettled(retirements).then(() => Promise.allSettled(handles.map(handle => handle.dispose()))).then(() => undefined);
  };
  const lifetimeRef = useRef<ReturnType<typeof createRetainedLifetimeV1> | null>(null);
  if (lifetimeRef.current === null) lifetimeRef.current = createRetainedLifetimeV1(() => retireShellRef.current());
  useEffect(() => {
    const lifetime = lifetimeRef.current!;
    lifetime.acquire();
    return () => lifetime.release();
  }, []);

  useEffect(() => {
    if (!primaryPluginId) return;
    if (loadedPluginsRef.current.some((entry) => entry.handle.pluginId === primaryPluginId)) return;
    void (async () => {
      const outcome = await installPlugin(primaryPluginId);
      if (outcome === "failed") {
        dispatch({ type: "SET_ERROR", value: shellLabel("ui.common.noPluginsLoaded") });
      }
    })();
  }, [primaryPluginId, installPlugin]);

  const sourceInputsRef = useRef({ registry, extensionRegistry, pluginOpInFlightRef, suppressedPluginIdsRef, loadedPluginsRef, sessionRef, pluginModuleUrlByIdRef, pluginArtifactRebuiltAtRef, installPlugin, reloadPlugin, uninstallPlugin });
  sourceInputsRef.current = { registry, extensionRegistry, pluginOpInFlightRef, suppressedPluginIdsRef, loadedPluginsRef, sessionRef, pluginModuleUrlByIdRef, pluginArtifactRebuiltAtRef, installPlugin, reloadPlugin, uninstallPlugin };
  const sourceWorkWakeRef = useRef<() => void>(() => {});
  const sourcePrimaryPluginIdRef = useRef(primaryPluginId);
  sourcePrimaryPluginIdRef.current = primaryPluginId;
  useEffect(() => {
    type SourceWork = { readonly kind: "load"; readonly rebuiltAt: number | undefined; readonly moduleUrl?: string; readonly token: object } | { readonly kind: "remove"; readonly token: object };
    const current = new Map<string, object>();
    const pending = new Map<string, SourceWork>();
    const active = new Map<string, { readonly work: SourceWork; readonly abort: AbortController }>();
    const idle = new Map<string, { readonly handle: PluginWasmHandle; readonly release: () => void }>();
    const limit = pluginInstallConcurrency();
    let closed = false;

    const stopIdle = (id: string): void => { idle.get(id)?.release(); idle.delete(id); };
    const blocked = (id: string, work: SourceWork): boolean => {
      const loaded = sourceInputsRef.current.loadedPluginsRef.current;
      const owner = loaded.find(entry => entry.handle.pluginId === id);
      if (!owner || work.kind === "load" && sourceInputsRef.current.suppressedPluginIdsRef.current.has(id)) { stopIdle(id); return false; }
      if (work.kind === "load" && (work.moduleUrl === undefined || sameGroupSourceUrlV1(work.moduleUrl, sourceInputsRef.current.pluginModuleUrlByIdRef.current.get(id))) && pluginAvailabilityRouteV1(true, sourceInputsRef.current.pluginArtifactRebuiltAtRef.current.get(id), work.rebuiltAt) === "drop") { stopIdle(id); return false; }
      const busy = pluginHandleHasActiveWorkV1(owner.handle);
      if (busy && idle.get(id)?.handle !== owner.handle) {
        stopIdle(id);
        const release = onPluginHandleWorkIdleV1(owner.handle, () => { stopIdle(id); pump(); });
        idle.set(id, { handle: owner.handle, release });
      } else if (!busy) stopIdle(id);
      try {
        return busy || captureProgramRetirementOwnersV1(loaded, sourceInputsRef.current.sessionRef.current, new Set([id])).length > 0 ||
          work.kind === "remove" && (id === sourcePrimaryPluginIdRef.current || hasRequiredPluginDependent(localPluginDependencyNodes(loaded), id));
      } catch { return true; }
    };

    const run = async (pluginId: string, work: SourceWork, signal: AbortSignal): Promise<boolean> => {
      const operations = sourceInputsRef.current.pluginOpInFlightRef.current;
      while (operations.has(pluginId)) await operations.waitForRelease(pluginId, signal);
      signal.throwIfAborted();
      if (blocked(pluginId, work)) return true;
      const predecessor = sourceInputsRef.current.loadedPluginsRef.current.find(entry => entry.handle.pluginId === pluginId)?.handle;
      let observedBlocked = false;
      const stillCurrent = (): boolean => {
        if (closed || current.get(pluginId) !== work.token) return false;
        if (blocked(pluginId, work)) { observedBlocked = true; return false; }
        return true;
      };
      const retryBlocked = (): boolean => !signal.aborted && predecessor !== undefined && sourceInputsRef.current.loadedPluginsRef.current.some(entry => entry.handle === predecessor) && (observedBlocked || blocked(pluginId, work));
      if (work.kind === "remove") {
        const fallback = (await pluginSource.list(signal)).find(entry => entry.pluginId === pluginId);
        signal.throwIfAborted();
        if (current.get(pluginId) !== work.token) return false;
        if (blocked(pluginId, work)) return true;
        if (fallback) {
          const loadedUrl = sourceInputsRef.current.pluginModuleUrlByIdRef.current.get(pluginId);
          if (sourceInputsRef.current.loadedPluginsRef.current.some(entry => entry.handle.pluginId === pluginId) && !sameGroupSourceUrlV1(fallback.moduleUrl, loadedUrl) && !sourceInputsRef.current.suppressedPluginIdsRef.current.has(pluginId)) {
            await sourceInputsRef.current.reloadPlugin(pluginId, undefined, signal, { selectedPluginIds: new Set<string>(), announcedModule: { pluginId, moduleUrl: fallback.moduleUrl }, isSelectionCurrent: stillCurrent });
          }
          return retryBlocked();
        }
        await sourceInputsRef.current.uninstallPlugin(pluginId, signal, "source", stillCurrent);
        return retryBlocked();
      }
      if (sourceInputsRef.current.suppressedPluginIdsRef.current.has(pluginId)) return false;
      const alreadyLoaded = sourceInputsRef.current.loadedPluginsRef.current.some((entry) => entry.handle.pluginId === pluginId);
      const loadedUrl = sourceInputsRef.current.pluginModuleUrlByIdRef.current.get(pluginId);
      const route = alreadyLoaded && work.moduleUrl !== undefined && !sameGroupSourceUrlV1(work.moduleUrl, loadedUrl) ? "hot-swap" : pluginAvailabilityRouteV1(alreadyLoaded, sourceInputsRef.current.pluginArtifactRebuiltAtRef.current.get(pluginId), work.rebuiltAt);
      const intent = { selectedPluginIds: new Set<string>(), isSelectionCurrent: stillCurrent, ...(work.moduleUrl === undefined ? {} : { announcedModule: { pluginId, moduleUrl: work.moduleUrl } }) };
      if (route === "hot-swap") await sourceInputsRef.current.reloadPlugin(pluginId, work.rebuiltAt, signal, intent);
      if (route === "install") await sourceInputsRef.current.installPlugin(pluginId, work.rebuiltAt, signal, intent);
      return retryBlocked();
    };

    const pump = (): void => {
      if (closed) return;
      for (const [pluginId, work] of pending) {
        if (active.size >= limit) return;
        if (active.has(pluginId) || blocked(pluginId, work)) continue;
        stopIdle(pluginId);
        pending.delete(pluginId);
        const abort = new AbortController();
        active.set(pluginId, { work, abort });
        void run(pluginId, work, abort.signal)
          .then(defer => { if (defer && !closed && current.get(pluginId) === work.token && !pending.has(pluginId)) pending.set(pluginId, work); })
          .catch((error) => {
            if (!abort.signal.aborted && !closed && current.get(pluginId) === work.token && blocked(pluginId, work)) pending.set(pluginId, work);
            else if (!abort.signal.aborted) console.error("[os-shell] plugin source operation failed", pluginId, error);
          })
          .finally(() => {
            active.delete(pluginId);
            pump();
          });
      }
    };

    const enqueue = (pluginId: string, work: SourceWork): void => {
      const running = active.get(pluginId);
      const previous = pending.get(pluginId) ?? (running?.abort.signal.aborted ? undefined : running?.work);
      if (work.kind === "remove" && previous?.kind === "remove") return;
      if (work.kind === "load" && previous?.kind === "load" && work.moduleUrl === previous.moduleUrl &&
          (work.rebuiltAt === undefined || (previous.rebuiltAt !== undefined && work.rebuiltAt <= previous.rebuiltAt))) return;
      stopIdle(pluginId);
      current.set(pluginId, work.token);
      pending.set(pluginId, work);
      running?.abort.abort();
    };

    sourceWorkWakeRef.current = pump;
    const unsubscribe = pluginSource.subscribe((event: PluginSourceEvent) => {
      if (closed) return;
      const registryIds = new Set([...sourceInputsRef.current.registry, ...sourceInputsRef.current.extensionRegistry].map((entry) => entry.pluginId));
      const { load, remove } = pluginSourceActionsV1(event, registryIds);
      for (const pluginId of remove) enqueue(pluginId, { kind: "remove", token: {} });
      for (const { pluginId, rebuiltAt, moduleUrl } of load) enqueue(pluginId, { kind: "load", rebuiltAt, ...(moduleUrl === undefined ? {} : { moduleUrl }), token: {} });
      pump();
    });
    return () => {
      closed = true;
      pending.clear();
      for (const id of idle.keys()) stopIdle(id);
      if (sourceWorkWakeRef.current === pump) sourceWorkWakeRef.current = () => {};
      for (const { abort } of active.values()) abort.abort();
      unsubscribe();
    };
  }, [pluginSource]);

  useEffect(() => { sourceWorkWakeRef.current(); }, [session, loadedPlugins, primaryPluginId]);

  const requestContextMenu = useCallback(
    async (request: PluginContextMenuRequest): Promise<readonly ContextMenuItemSpec[]> => {
      if (!session) return [];
      const spawnedIds = spawnedAppsRef.current.map(entry => entry.id);
      const windowId = request.windowInstanceId;
      if (windowId && windowProgramGoneV1(windowId, spawnedIds)) return [];
      const owner = windowId ? spawnedIdOfWindowInstanceV1(windowId, spawnedIds) : null;
      const spawned = spawnedAppsRef.current.find(entry => entry.id === owner);
      const entry = loadedPlugins.find(entry => entry.handle.pluginId === (spawned?.pluginId ?? session.pluginId));
      if (!entry?.handle.contextMenu) return [];
      const app = spawned ? entry.manifest.apps.find(candidate => candidate.id === spawned.appId) : session.app;
      if (!app) return [];
      const target = spawned ? { pluginId: spawned.pluginId, instanceId: spawned.instanceId, app, viewState: spawnedProgramViewStateV1(session.viewState, app) } : session;
      const base = resolvedTargetViewState(target, true);
      const guest = guestWindowIdV1(windowId, spawnedIds);
      const viewState = guest ? hostArmedViewContext(base, base.activeToolId, guest) : panelViewContext(base);
      if (!viewState) return [];
      return entry.handle.contextMenu(target.instanceId, guest ? { ...request, windowInstanceId: guest } : request, viewState);
    },
    [resolvedTargetViewState, loadedPlugins, session, spawnedAppsRef],
  );
  return { postBrowserActorViewState, requestContextMenu };
}
