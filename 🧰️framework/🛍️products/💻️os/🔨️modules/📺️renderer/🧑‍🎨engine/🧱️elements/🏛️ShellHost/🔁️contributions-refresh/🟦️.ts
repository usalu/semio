/** 🔁️ Contribution publishing, the ui refresh pass, its coalescing lane and refreshUi.
 *
 * 🧱️ Child hook module of {@link ../🟦️.tsx | ShellHost}: `useContributionsAndRefresh` runs the original statements in order and returns the bindings later hooks and the render read; the parent merges them into the shared core object.
 */

import { THEME_SCOPE_EXTENSION_ID } from "../../🎨️ThemeScopeHost/🌈️scope/🟦️.ts";
import { useCallback, useEffect, useMemo, useRef } from "../../⚛️react-port/🟦️.ts";
// #region 🔌️Adapters
import {
  consumedTopicsForApp,
  scopeContributionsJson,
  type Effect,
  normalizeAppLabelsOverlay,
  panelTabKindId,
  type PluginAppLabelsOverlay,
  type PluginUiRefreshSectionResponse,
  resolveExternalSlots,
  hasExternalSlots,
  retireContributorInstances,
  windowLayoutWindowIdsV1,
  type BuiltNode,
  type UiDirtyScope
} from "@semio-tech/framework";
import { programInputsV1, contributionsReceiverSessionV1, withProgramEntriesV1 } from "../🪟️spawned-program/🟦️.ts";
import { MEDIA_TRANSPORT_EXTENSION_ID } from "../../🎬️MediaTransportHost/🟦️.tsx";
import { contributingProgramsV1, contributionsGenerationV1, extensionDependencyRefusalsV1, extensionRefusalTextsV1 } from "../../🛠️ShellHelpers/🧩️extension-lifecycle/🟦️.ts";
import { type ActiveSession, type LoadedProgramState, localProgramsV1, programPluginIdV1, sessionProgramsV1 } from "../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { type ExtraWindowInstance } from "../../🐚️Shell/🗃️state-shapes/🟦️.ts";
import type { ViewModel } from "../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import { useShellScope } from "@semio-tech/ui-react";
import { toolRunTraceCursorViewState } from "../../⏯️tool-run-trace/🟦️.tsx";
import {
  applyFrameworkLayoutSeed,
  flattenPanelTabLeaves,
  withoutUiRefreshSectionsV1,
  uiRefreshSectionsOnlyV1,
  guestRefusalFaultV1,
  retitleWindowLayoutNode
} from "../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import {
  applyUiRefreshResponseToCache,
  buildUiRefreshRequest,
  treeRefreshRequestsForOwnersV1, refreshTreeOwnersV1, filterSupersededWindowPagesV1,
  createUiRefreshCoalescerV1, uiRefreshScreenTurnV1,
  withUiRefreshEffectsV1,
  type UiRefreshCoalescerV1,
  uiRefreshAlreadyAnsweredV1,
  mergeRecordPreservingIdentity,
  mergeUiDirtyScopeV1,
  preserveJsonIdentity,
  sessionWindowInstances,
  partitionSessionWindows,
  holdHiddenPanelsV1,
  mountedFocusWindowId
} from "../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
// #endregion 🔌️Adapters
import { retireSkippedWindowBodies } from "../🪟️mounted-window-refresh/🟦️.ts";
import { createContributionsPublisher, type ContributionsPublishOutcome, type ContributionsReceiverLease, type ContributionsSessionKey } from "../../🛠️ShellHelpers/🧩️contributions/🟦️.ts";
import { publishProgramContributionsInstalledV1 } from "@semio-tech/framework";
import { contributionFailureNoticeV1 } from "../../🛠️ShellHelpers/🧩️contributions/notice.ts";
import { guestIngressGenerationV1, isPluginInstanceRetiredV1, pluginInstanceWasRetiredV1 } from "../../🔌️PluginRuntime/🟦️.tsx";
import { hopTrace } from "@semio-tech/framework-trace";
import { seededActiveWindowId } from "../🎚️shell-model/🟦️.tsx";
import { appCommandInvocation, appOwnsCommand, encodeAppCommandInvocation } from "../📨️window-invocation/🟦️.ts";
import { appContributionCommandV1, contributionCommandArgumentsV1, hostedContributionReceiversV1 } from "../../🛠️ShellHelpers/🧩️contributions/📨️command/🟦️.ts";
import { traceCommitToNextFrame } from "../🔌️extension-runtime/🟦️.ts";
import { logUnlessRetiredV1, publishPanelBodiesV1, publishWindowBodiesV1, windowUiBodiesV1, withLocalizedWindowKindLabels } from "../🧱️built-node-stores/🟦️.ts";
import { guestLayoutReseedsV1 } from "../🚑️guest-recovery/🟦️.ts";
import type { ShellCoreAfterFocusAndInput } from "../🎮️focus-and-input/🟦️.tsx";
import { applyProgramUtilitiesV1 } from "../🎯️requested-utility/🟦️.ts";

//#region FrameworkOsShell
/** 🧩️ What one contributions push is computed against — captured per publish, never read off a
 * render closure, so the unit a superseded refresh started still finishes against the closure it
 * was started with. */
type ContributionsEnvironment = {
  readonly loadedPlugins: readonly LoadedProgramState[];
  readonly disabledExtensionIds: ReadonlySet<string>;
  readonly session: ActiveSession;
  readonly targetViewState: ViewModel;
  readonly current: () => boolean;
  /** 🔁️ Runs an install's own re-arm effects against the RECEIVER — the program the pack was pushed into,
   * with its own app — never against whatever session happens to be primary. */
  readonly dispatchDeferredEffects: (receiver: ActiveSession, effects: readonly Effect[]) => void;
};

/** 🚪️ `hostInputs` says this request carries a render input the GUEST has not seen — view state, an
 * armed utility, a locale switch, a newly mounted window. It is the default, because a request that
 * cannot prove otherwise must never be joined onto a pass that crossed before it; only the
 * completion path, which knows whether its own effects rewrote a guest render input, lowers it. */
type UiRefreshLaneRequest = {
  readonly session: ActiveSession;
  readonly scope: UiDirtyScope;
  readonly extraInstances?: readonly ExtraWindowInstance[];
  readonly replaceBodies: boolean;
  readonly hostInputs: boolean;
};

export type ShellCoreAfterContributionsAndRefresh = ShellCoreAfterFocusAndInput & ReturnType<typeof useContributionsAndRefresh>;

/**
 * ♻️ Publishes contributions, runs the coalesced ui refresh pass and keeps window titles in the active locale.
 *
 * 🗣️ Keeps already-built window titles (workbench layout, extra spawned windows) in sync on every locale/terminology switch — `refreshUi` only rebuilds `shellLayout` from scratch on a session change, so an existing session's baked-in titles would otherwise go stale.
 *
 * 🌐️ And asks the GUEST to re-render, because the titles are only the shell's own half. Every label
 * inside a guest-authored body — the outliner's section headings, its per-row Hide/Lock actions, the
 * inspector's field names — is resolved by the program against `ViewModel::locale` at the moment it
 * rendered (`🗣️terminology/🦀️.rs`'s `puzzle3d_labels`), so a language switch that requests no refresh
 * leaves every one of those bodies in the previous language for as long as nothing else happens to
 * dirty them. Measured on `:6013`: with the actor-revocation of §1 fixed, `locale-switch` brought the
 * whole shell roster back German while the outliner still read "OBJECTS / Hide / Lock / REFERENCES"
 * (ticket 26/09/02 wave B40 §3). `replaceBodies` because a language change re-authors EVERY string:
 * the hash-conditional path must not be allowed to keep a body it cached under the old locale, and
 * the live UI stores hold rendered text of their own.
 */
export function useContributionsAndRefresh(core: ShellCoreAfterFocusAndInput) {
  const traceRoot = useShellScope().rootRef;
  const {
    hostMode, dispatch, session, uiLocale, uiTerminology, forceReloadLiveUiStoresV1, appLabelsOverlay,
    refreshGenerationRef, replaceBodiesGenerationRef, contributorInstancesRef,
    contributorPassesRef, externalSlotNodesRef, layoutSeedKeyRef, layoutCarryRef, extraWindowCounterRef, extraWindowInstancesRef,
    uiRefreshCacheRef, sessionRef, treeWindowSchedulerRef, refreshUiRef, panelTreeConfigCacheRef, builtNodeStoreCacheRef,
    identityRef, refreshDirectoryHomeRef, captureDialogOrigin, captureEffectOwner, captureProgramEffectOwner,
    browserActorForSessionV1, publishUiRefreshSectionsV1, loadedPluginsRef, registry, extensionLedgerRef, spawnedIdsRef,
    activeUtilityByWindowIdRef, activeWindowIdRef, shellStateRef, toolRegisters, resolvedTargetViewState, writeUtilityRegister
  } = core;
  
  /**
   * 🧩️ The host→guest contributions push, owned OUTSIDE `refreshUi`'s generation race.
   *
   * `refreshUi` bumps `refreshGenerationRef` on every call and abandons itself whenever the
   * generation moves under one of its awaits. The push used to sit inside that guard and `await` a
   * guest document read, so a guest re-arming a faulting `flowEvalTick` (which settles into another
   * refresh) superseded every push mid-read and the closure never crossed — 45 s of live console
   * with zero `[TRACE] contributions …` lines (ticket 26/09/09/PROCEDURAL-3D-END-TO-END). The unit
   * now lives in {@link createContributionsPublisher} and awaits nothing before the crossing: the pack
   * is cut by the receiver's `consumes` row alone (never by a document read), once per registry
   * generation, and installed per plugin, instance and content.
   */
  const registrations = useMemo(() => createContributionsPublisher<{ json: string; send: () => Promise<void> }>({
    registryGeneration: ({ json }) => json,
    buildPack: (_, { json }) => json,
    install: (_, __, { send }) => send(),
  }), []);
  const contributionsPublisherRef = useRef<ReturnType<typeof createContributionsPublisher<ContributionsEnvironment>> | null>(null);
  if (contributionsPublisherRef.current === null) {
    contributionsPublisherRef.current = createContributionsPublisher<ContributionsEnvironment>({
      registryGeneration: (environment) => contributionsGenerationV1(environment.loadedPlugins.map((entry) => ({ pluginId: programPluginIdV1(entry), manifest: entry.manifest })), environment.disabledExtensionIds),
      buildPack: (session, environment) => {
        const loadedForScope = contributingProgramsV1(environment.loadedPlugins.map((entry) => ({ pluginId: programPluginIdV1(entry), manifest: entry.manifest })), environment.disabledExtensionIds).map((entry) => ({ pluginId: entry.pluginId, manifest: { topicContributions: entry.manifest.topicContributions } }));
        const receiver = environment.loadedPlugins.find((entry) => entry.handle.pluginId === session.pluginId);
        const scopedContributionsJson = scopeContributionsJson(loadedForScope, receiver === undefined ? session.pluginId : programPluginIdV1(receiver), session.consumedTopics);
        return scopedContributionsJson;
      },
      install: async (session, json, environment) => {
        const handle = environment.loadedPlugins.find(entry => entry.handle.pluginId === session.pluginId)?.handle;
        const targetApp = environment.session.app;
        const command = appContributionCommandV1(targetApp);
        if (!handle || !command) return;
        if (!environment.current()) throw new Error("contributions.receiver-retired");
        try {
          const args = contributionCommandArgumentsV1(command, json);
          const invocation = appCommandInvocation(session.pluginId, targetApp, command.id, args);
          const response = handle.handleCommandInvocation
            ? await handle.handleCommandInvocation(session.instanceId, invocation, environment.targetViewState)
            : await handle.handleCommand?.(session.instanceId, JSON.stringify(invocation), environment.targetViewState);
          if (response?.requestedEffects?.length && environment.current()) environment.dispatchDeferredEffects(environment.session, response.requestedEffects);
        } catch (error) {
          if (!isPluginInstanceRetiredV1(error)) throw error;
        }
      },
      onInstalled: (session, json) => {
        if (typeof window !== "undefined") publishProgramContributionsInstalledV1(window, { receiver: { pluginId: session.pluginId, appId: session.appId, instanceId: session.instanceId }, json });
      },
      onRetired: (receiver) => {
        if (typeof window !== "undefined") publishProgramContributionsInstalledV1(window, { receiver, json: "[]" });
      },
    });
  }

  /** 🧩️ Starts (or joins) the contributions unit for one session and reports what it decided. The
   * environment is captured HERE, where the live host bindings are in scope, so the unit never reads
   * a stale render closure and `refreshUi` owes it nothing but an `await`.
   *
   * 🪟️ Each primary, spawned and hosted app receives the pack for its own declared topics and view. */
  const publishContributions = useCallback(
    async (nextSession: ActiveSession, loaded: readonly LoadedProgramState[], lease?: ContributionsReceiverLease): Promise<ContributionsPublishOutcome> => {
      const consumedTopics = consumedTopicsForApp(registry, loaded.map((program) => ({ pluginId: programPluginIdV1(program), manifest: program.manifest })), loaded.find((program) => program.handle.pluginId === nextSession.pluginId)?.catalogModule?.pluginId ?? nextSession.pluginId, nextSession.app.id);
      const key: ContributionsSessionKey = { pluginId: nextSession.pluginId, appId: nextSession.app.id, instanceId: nextSession.instanceId, consumedTopics };
      const owner = captureProgramEffectOwner(nextSession);
      const current = () => lease?.isCurrent() !== false && core.isCurrentEffectOwner(owner) && !pluginInstanceWasRetiredV1(nextSession.pluginId, nextSession.instanceId);
      const disabledExtensionIds = new Set(extensionLedgerRef.current.filter((entry) => !entry.enabled).map((entry) => entry.extensionId));
      const outcome = await contributionsPublisherRef.current!.publish(key, {
        loadedPlugins: loaded,
        disabledExtensionIds,
        session: nextSession,
        targetViewState: lease ? nextSession.viewState : resolvedTargetViewState(nextSession),
        current,
        dispatchDeferredEffects: (receiver, deferredEffects) =>
          queueMicrotask(() => {
            if (!current()) return;
            const live = sessionRef.current;
            if (!live) {
              console.error(`[os-shell] ${deferredEffects.length} deferred effect(s) for "${receiver.pluginId}" dropped: no live session`);
              return;
            }
            const binding = core.spawnedAppsRef.current.find(entry => entry.pluginId === receiver.pluginId && entry.appId === receiver.app.id && entry.instanceId === receiver.instanceId);
            const workspace = binding ? core.spawnedWorkspacesRef.current.read(binding) : undefined;
            const target = lease ? receiver : contributionsReceiverSessionV1(receiver, live, workspace);
            void core.applyHostEffects(deferredEffects, target, { kind: "full" }, captureProgramEffectOwner(target)).catch(logUnlessRetiredV1(`[os-shell] contributions re-arm of "${receiver.pluginId}" #${receiver.instanceId} failed`));
          }),
      }, lease);
      if (outcome.status === "failed") {
        const notice = contributionFailureNoticeV1(outcome, current(), core.uiLocaleRef.current, guestRefusalFaultV1(outcome.reason));
        if (notice !== null) core.showTransientNoticeRef.current(notice.text, "error", notice.code);
      }
      return outcome;
    },
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [captureProgramEffectOwner, registry, resolvedTargetViewState],
  );
  /** 🧩️ Installing, updating, disabling and removing take effect in the open document: a changed set of contributing programs
   * asks for one refresh, which pushes the new contributions; a refused extension says why. */
  const contributingPrograms = core.loadedPlugins.filter((entry) => entry.manifest.topicContributions?.length).map((entry) => ({ pluginId: programPluginIdV1(entry), manifest: entry.manifest }));
  const contributingKey = contributionsGenerationV1(contributingPrograms, new Set(core.extensionLedger.filter((entry) => !entry.enabled).map((entry) => entry.extensionId)));
  useEffect(() => {
    for (const text of extensionRefusalTextsV1(extensionDependencyRefusalsV1(contributingPrograms), uiLocale)) core.showTransientNoticeRef.current(text, "error", "extension.refused");
    const live = sessionRef.current;
    if (live) void refreshUiRef.current?.(live, { kind: "full" })?.catch(logUnlessRetiredV1("[os-shell] extension change refresh failed"));
  }, [contributingKey]);

  /** 🔚 A session switch abandons whatever contributions unit is still resolving for the instance
   * that is going away: its closure must never be installed into an instance nobody is looking at,
   * and the next session re-resolves its own operator scope from scratch. */
  useEffect(() => {
    if (!session) return;
    const owner = { pluginId: session.pluginId, instanceId: session.instanceId };
    return () => {
      contributionsPublisherRef.current?.retire(owner);
      registrations.retire(owner);
    };
  }, [session?.pluginId, session?.instanceId, registrations]);

  /** 🪟️ The window ids the CURRENT mode layout mounts — assigned every render from
   * `effectiveModeLayout` (declared far below, where the layout itself is resolved). A refresh pass
   * asks the guest only for these; see {@link partitionSessionWindows}. */
  const mountedWindowIdsRef = useRef<ReadonlySet<string>>(new Set<string>());
  /** 🪟️ Windows a pass skipped because the layout did not mount them. The effect beside
   * `effectiveModeLayout` fetches any of these the moment the layout DOES mount them, so a mode switch
   * that races a refresh cannot leave a freshly mounted pane on a pending body. */
  const unmountedSkippedWindowBodiesRef = useRef<ReadonlyMap<string, string>>(new Map<string, string>());
  /** 👁️ The panel tab ids on screen, assigned every render by the panel hosting; `null` until it first ran. */
  const shownPanelTabIdsRef = useRef<ReadonlySet<string> | null>(null);
  /** 🙈️ Hidden panels a pass did not ask for, by tab id with their body key; fetched when shown. */
  const heldPanelBodiesRef = useRef(new Map<string, string>());
  const runUiRefreshPass = useCallback(
    async (nextSession: ActiveSession, scopeArg: UiDirtyScope, extraInstancesOverride: readonly ExtraWindowInstance[] | undefined, replaceBodies: boolean, captureOwedEffects: (owed: { effects: readonly Effect[]; session: ActiveSession; owner: ReturnType<typeof captureEffectOwner>; scope: UiDirtyScope }) => void) => {
      if (scopeArg.kind === "none") return;
      const layoutSeedKey = `${nextSession.pluginId}:${nextSession.app.id}:${nextSession.instanceId}`;
      const refreshOwner = captureEffectOwner(nextSession, captureDialogOrigin(nextSession));
      const generation = ++refreshGenerationRef.current;
      if (replaceBodies) replaceBodiesGenerationRef.current = generation;
      const loadedPlugins = loadedPluginsRef.current;
      const program = loadedPlugins.find((entry) => entry.handle.pluginId === nextSession.pluginId)?.handle;
      if (!program) return;
      const contributionsInstalled = publishContributions(nextSession, sessionProgramsV1(loadedPlugins, nextSession.pluginId));
      const isSessionSwitch = layoutSeedKeyRef.current !== layoutSeedKey;
      let scope = scopeArg;
      if (isSessionSwitch) {
        await retireContributorInstances(contributorInstancesRef.current, (entry) => !entry.ownerId.startsWith(`${nextSession.pluginId}:${nextSession.instanceId}:`));
        contributorPassesRef.current.clear();
        externalSlotNodesRef.current.clear();
        uiRefreshCacheRef.current = new Map();
        scope = { kind: "full" };
        treeWindowSchedulerRef.current?.reset();
        panelTreeConfigCacheRef.current = new Map();
        heldPanelBodiesRef.current.clear();
      }
      const cache = uiRefreshCacheRef.current;
      const layoutSeed = guestLayoutReseedsV1(layoutSeedKeyRef.current, layoutCarryRef.current, layoutSeedKey) ? applyFrameworkLayoutSeed(nextSession.app.defaultLayout, withLocalizedWindowKindLabels(nextSession.app.windowKinds), appLabelsOverlay, uiTerminology, uiLocale) : undefined;
      const extraInstancesForFetch = extraInstancesOverride ?? layoutSeed?.extraInstances ?? extraWindowInstancesRef.current;
      const windowInstances = sessionWindowInstances(nextSession.app, extraInstancesForFetch);
      const mountedIds = layoutSeed ? windowLayoutWindowIdsV1(layoutSeed.modeLayout) : mountedWindowIdsRef.current;
      const { fetched: fetchWindowInstances, skipped: unmountedWindowInstances } = partitionSessionWindows(windowInstances, mountedIds);
      const addressedWindow = fetchWindowInstances.find((instance) => instance.id === nextSession.viewState.windowId);
      const pendingBodies = windowInstances.map((instance) => [instance.id, undefined] as const);
      const pendingWindows = publishWindowBodiesV1(builtNodeStoreCacheRef.current, layoutSeedKey, pendingBodies);
      dispatch({ type: "SET_WINDOW_UI_BY_WINDOW_ID", value: (current) => windowUiBodiesV1(current, pendingWindows) });
      const appRegistrationsJson = JSON.stringify(localProgramsV1(loadedPlugins).flatMap((entry) => (entry.manifest.apps ?? []).map((app) => ({ pluginId: entry.handle.pluginId, app }))));
      const treeStamp = treeWindowSchedulerRef.current!.stamp();
      const viewState: ViewModel = {
        ...nextSession.viewState,
        locale: uiLocale,
        terminology: uiTerminology,
        sessionIdentity: identityRef.current ? { userId: identityRef.current.userId, displayName: identityRef.current.displayName } : undefined,
        windowInstances: fetchWindowInstances.map((instance) => ({ id: instance.id, windowKindId: instance.windowKindId })),
        windowId: addressedWindow?.id,
        activeWindowKindId: addressedWindow?.windowKindId,
        ...programInputsV1({ pluginId: nextSession.pluginId, appId: nextSession.app.id, instanceId: nextSession.instanceId, spawnedId: null }, fetchWindowInstances, toolRegisters, activeUtilityByWindowIdRef.current, addressedWindow?.id),
        toolRunTraceCursorByWindowId: toolRunTraceCursorViewState(traceRoot, fetchWindowInstances.map((instance) => instance.id)),
        focusedWindowId: mountedFocusWindowId(fetchWindowInstances, activeWindowIdRef.current),
      };
      const panelTabLeaves = flattenPanelTabLeaves(nextSession.app.panelTabs);
      if (unmountedWindowInstances.length) {
        for (const instance of unmountedWindowInstances) {
          cache.delete(`window:${instance.id}`);
          externalSlotNodesRef.current.delete(`${nextSession.pluginId}:${nextSession.instanceId}:window:${instance.id}`);
        }
        await retireSkippedWindowBodies(unmountedWindowInstances, () => unmountedSkippedWindowBodiesRef.current, value => { unmountedSkippedWindowBodiesRef.current = value; }, async instance => {
          const ownerId = `${nextSession.pluginId}:${nextSession.instanceId}:window:${instance.id}`;
          await retireContributorInstances(contributorInstancesRef.current, entry => entry.ownerId === ownerId);
        });
      }
      const fetchPanelLeaves = holdHiddenPanelsV1(panelTabLeaves, isSessionSwitch ? null : shownPanelTabIdsRef.current, scope, cache, heldPanelBodiesRef.current);
      const built = buildUiRefreshRequest(scope, fetchWindowInstances, fetchPanelLeaves, viewState, cache);
      const browserActor = browserActorForSessionV1(nextSession);
      const request = browserActor === null ? built : withoutUiRefreshSectionsV1(built);
      const sectionRequest = uiRefreshSectionsOnlyV1(request);
      const bodyRequest = sectionRequest === null ? request : withoutUiRefreshSectionsV1(request);
      let sectionFailure: { readonly error: unknown } | null = null;
      if (bodyRequest) {
        const ownerRequests = treeRefreshRequestsForOwnersV1(bodyRequest, owner => treeWindowSchedulerRef.current!.viewStateFields(owner), id => `window:${id}`, body => `panel:${body}`);
        const response = await hopTrace.timeAsync("refresh.guest", { instanceId: nextSession.instanceId, scope: scope.kind, windows: (bodyRequest.windows ?? []).length, panels: (bodyRequest.panels ?? []).length, measuresRequested: built?.measures !== undefined, browserActorOwnsMeasures: browserActor !== null }, () =>
          refreshTreeOwnersV1(ownerRequests, request => program.refreshUi(nextSession.instanceId, request)),
        );
        treeWindowSchedulerRef.current!.markCovered([...(bodyRequest.windows ?? []).map(target => `window:${target.key}`), ...(bodyRequest.panels ?? []).map(target => `panel:${target.bodyKey ?? target.key}`)], treeStamp);
        if (response.requestedEffects?.length) captureOwedEffects({ effects: response.requestedEffects, session: nextSession, owner: refreshOwner, scope: scopeArg });
        if (generation !== refreshGenerationRef.current && !(replaceBodies && generation === replaceBodiesGenerationRef.current)) return;
        const slotContext = {
          plugins: new Map(loadedPlugins.filter((entry) => !extensionLedgerRef.current.some((extension) => extension.extensionId === entry.handle.pluginId && !extension.enabled)).map((entry) => [entry.handle.pluginId, entry.handle])),
          contributorInstances: contributorInstancesRef.current,
          contributorPasses: contributorPassesRef.current,
          viewState,
          onEffects: (pluginId: string, instanceId: number, effects: readonly Effect[]) => queueMicrotask(() => {
            const contributor = [...contributorInstancesRef.current.values()].find(entry => entry.pluginId === pluginId && entry.instanceId === instanceId);
            const app = loadedPluginsRef.current.find(entry => entry.handle.pluginId === pluginId)?.manifest.apps.find(app => app.id === contributor?.appId);
            if (!contributor?.viewState || !app) return;
            const target = { pluginId, instanceId, app, viewState: contributor.viewState };
            void core.applyHostEffects(effects, target, { kind: "full" }, captureProgramEffectOwner(target)).catch(logUnlessRetiredV1("[os-shell] extension effects failed"));
          }),
          onError: (extension: string, error: unknown) => console.error("[os-shell] extension render failed", extension, error),
          hostExtensions: new Set([MEDIA_TRANSPORT_EXTENSION_ID, THEME_SCOPE_EXTENSION_ID]),
        };
        const stagedExternalSlots = new Map<PluginUiRefreshSectionResponse, { ownerId: string; raw: BuiltNode }>();
        const resolveIfChanged = async (entry: PluginUiRefreshSectionResponse, section: string): Promise<PluginUiRefreshSectionResponse> => {
          const ownerId = `${nextSession.pluginId}:${nextSession.instanceId}:${section}:${entry.key}`;
          const raw = (entry.value as BuiltNode | undefined) ?? externalSlotNodesRef.current.get(ownerId);
          if (!raw) return entry;
          const ownerView = ownerRequests.find(request => (section === "window" ? request.windows : request.panels)?.some(target => target.key === entry.key))?.viewState ?? viewState;
          const resolved = { ...entry, value: await resolveExternalSlots(raw, { ...slotContext, viewState: ownerView, ownerId }) };
          stagedExternalSlots.set(resolved, { ownerId, raw });
          return resolved;
        };
        const acceptedWindowPages = (candidate: typeof response) => ownerRequests.reduce((reply, ownerRequest) => filterSupersededWindowPagesV1(
          ownerRequest, reply, id => treeWindowSchedulerRef.current!.viewStateFields(`window:${id}`),
        ), candidate);
        const accepted = acceptedWindowPages(response);
        const [resolvedWindows, resolvedPanels] = await hopTrace.timeAsync("refresh.slots", { instanceId: nextSession.instanceId, scope: scope.kind }, () =>
          Promise.all([Promise.all((accepted.windows ?? []).map((entry) => resolveIfChanged(entry, "window"))), Promise.all((response.panels ?? []).map((entry) => resolveIfChanged(entry, "panel")))]),
        );
        if (generation === refreshGenerationRef.current) {
          for (const receiver of hostedContributionReceiversV1(nextSession, contributorInstancesRef.current, loadedPlugins)) {
            void publishContributions(receiver.session, sessionProgramsV1(loadedPlugins, receiver.session.pluginId), receiver.lease)
              .catch(logUnlessRetiredV1("[os-shell] hosted contribution push failed"));
          }
        }
        if (generation !== refreshGenerationRef.current && !(replaceBodies && generation === replaceBodiesGenerationRef.current)) return;
        const currentReply = acceptedWindowPages({ ...response, windows: resolvedWindows, panels: resolvedPanels });
        for (const entry of [...(currentReply.windows ?? []), ...resolvedPanels]) {
          const slots = stagedExternalSlots.get(entry);
          if (!slots) continue;
          if (hasExternalSlots(slots.raw)) externalSlotNodesRef.current.set(slots.ownerId, slots.raw);
          else externalSlotNodesRef.current.delete(slots.ownerId);
        }
        applyUiRefreshResponseToCache(cache, currentReply);
      }
      const publishBodies = (): void => {
        const appliedBodies = windowInstances.map((instance) => [instance.id, cache.get(`window:${instance.id}`)?.value as BuiltNode | undefined] as const);
        const windowHeads = publishWindowBodiesV1(builtNodeStoreCacheRef.current, layoutSeedKey, appliedBodies);
        dispatch({ type: "SET_WINDOW_UI_BY_WINDOW_ID", value: (current) => windowUiBodiesV1(current, windowHeads) });
        const panelStores = publishPanelBodiesV1(
          builtNodeStoreCacheRef.current,
          panelTabLeaves.filter((tab) => tab.bodyKey).map((tab) => [panelTabKindId(tab.kind), cache.get(`panel:${panelTabKindId(tab.kind)}`)?.value as BuiltNode | undefined] as const),
        );
        dispatch({ type: "SET_PANEL_BODY_STORE_BY_KEY", value: (current) => mergeRecordPreservingIdentity(current, withProgramEntriesV1(current, null, spawnedIdsRef.current, panelStores)) });
        if (replaceBodies) forceReloadLiveUiStoresV1(layoutSeedKey, cache);
      };
      let bodiesPublished = false;
      if (bodyRequest && sectionRequest) {
        publishBodies();
        bodiesPublished = true;
      }
      if (sectionRequest) {
        try {
          const sections = await hopTrace.timeAsync("refresh.sections", { instanceId: nextSession.instanceId, scope: scope.kind }, () => program.refreshUi(nextSession.instanceId, sectionRequest));
          if (sections.requestedEffects?.length) captureOwedEffects({ effects: sections.requestedEffects, session: nextSession, owner: refreshOwner, scope: scopeArg });
          if (generation !== refreshGenerationRef.current && !(replaceBodies && generation === replaceBodiesGenerationRef.current)) return;
          applyUiRefreshResponseToCache(cache, { ...sections, windows: [], panels: [] });
        } catch (error) {
          sectionFailure = { error };
        }
      }
      const closeApplySpan = hopTrace.open("refresh.apply", { instanceId: nextSession.instanceId, scope: scope.kind });
      if (!bodiesPublished) publishBodies();
      publishUiRefreshSectionsV1(cache, browserActorForSessionV1(nextSession));
      applyProgramUtilitiesV1(cache, nextSession.app, fetchWindowInstances, null, writeUtilityRegister, windowInstances);
      const freshAppLabelsOverlay = normalizeAppLabelsOverlay(cache.get("labels")?.value as Partial<PluginAppLabelsOverlay> | undefined);
      dispatch({ type: "SET_APP_LABELS_OVERLAY", value: (current) => preserveJsonIdentity(current, freshAppLabelsOverlay) });
      closeApplySpan();
      traceCommitToNextFrame({ instanceId: nextSession.instanceId, scope: scope.kind });
      if (isSessionSwitch) layoutSeedKeyRef.current = layoutSeedKey;
      if (layoutSeed) {
        layoutCarryRef.current = null;
        extraWindowInstancesRef.current = layoutSeed.extraInstances;
        extraWindowCounterRef.current = layoutSeed.extraInstances.length;
        dispatch({ type: "SET_EXTRA_WINDOW_INSTANCES", value: layoutSeed.extraInstances });
        dispatch({ type: "SET_SHELL_LAYOUT", value: layoutSeed.modeLayout });
        dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: seededActiveWindowId(layoutSeed.modeLayout) });
      }
      const contributionOutcome = await contributionsInstalled;
      if (contributionOutcome.status === "retired") return;
      if (contributionOutcome.status === "failed") console.error(`[os-shell] contributions push into "${nextSession.pluginId}" #${nextSession.instanceId} failed: ${contributionOutcome.reason}`);
      if (appRegistrationsJson && appOwnsCommand(nextSession.app, "setAppRegistrations")) {
        const handle = loadedPlugins.find((entry) => entry.handle.pluginId === nextSession.pluginId)?.handle;
        if (handle?.handleCommand) {
          const outcome = await registrations.publish({ pluginId: nextSession.pluginId, appId: nextSession.app.id, instanceId: nextSession.instanceId, consumedTopics: [] }, {
            json: appRegistrationsJson,
            send: async () => {
              const wire = encodeAppCommandInvocation(nextSession.pluginId, nextSession.app, "setAppRegistrations", { json: appRegistrationsJson });
              if (!handle.handleCommand || pluginInstanceWasRetiredV1(nextSession.pluginId, nextSession.instanceId)) throw new Error("registration.receiver-retired");
              await handle.handleCommand(nextSession.instanceId, wire, resolvedTargetViewState(nextSession));
            },
          });
          if (outcome.status === "failed" && !pluginInstanceWasRetiredV1(nextSession.pluginId, nextSession.instanceId)) console.error("setAppRegistrations command failed", outcome.reason);
        }
      }
      if (sectionFailure) throw sectionFailure.error;
    },
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [appLabelsOverlay, hostMode, toolRegisters, publishContributions, registrations, uiLocale, uiTerminology],
  );

  
  const runUiRefreshPassRef = useRef(runUiRefreshPass);
  runUiRefreshPassRef.current = runUiRefreshPass;
  const applyHostEffectsRef = useRef<(effects: readonly Effect[], baseSession: ActiveSession, uiScope: UiDirtyScope | undefined, effectOwner: ReturnType<typeof captureEffectOwner>, windowViewInputBody?: string, observe?: (publication: "applied" | "unavailable") => void) => Promise<void>>(async () => {});
  core.applyHostEffectsRef = applyHostEffectsRef;
  /** 🤝️ The shell's one ui-refresh lane — see {@link createUiRefreshCoalescerV1} for the three
   * properties it holds (every request owed until a pass covers it, a failed pass never ends the lane,
   * and a pass may ask for another pass but never wait for one).
   *
   * Why the lane exists at all: a pass abandons itself when `refreshGenerationRef` moves under one of
   * its awaits, which is right only while a pass finishes faster than passes are requested. On the
   * served procedural editor it does not — every `flowEvalTick` completion of a converging preview
   * demands a full pass, and one guest crossing during a brep solve was measured at 15-16 s while
   * completions arrived every few seconds, so each pass was superseded before it applied and NOTHING
   * the guest re-rendered reached the shell (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
   *
   * 🔁️ A pass's own `requestedEffects` are applied OUTSIDE the pass (`withUiRefreshEffectsV1`, voided
   * below): applying an effect re-enters `refreshUi`, and a pass that awaits its own re-entrant
   * request waits on itself. */
  const uiRefreshLaneRef = useRef<UiRefreshCoalescerV1<UiRefreshLaneRequest> | null>(null);
  /** 🚪️ The guest ingress generation the pass in flight submitted its own turn under, `null` while no
   * pass is running. It is captured INSIDE the pass, immediately before the guest crossing, because
   * that instant — not the instant the request was made — is what a joiner must be compared against. */
  const passIngressRef = useRef<number | null>(null);
  if (!uiRefreshLaneRef.current) {
    uiRefreshLaneRef.current = createUiRefreshCoalescerV1<UiRefreshLaneRequest>(
      async (request) => {
        passIngressRef.current = guestIngressGenerationV1(request.session.instanceId);
        await withUiRefreshEffectsV1<{ effects: readonly Effect[]; session: ActiveSession; owner: ReturnType<typeof captureEffectOwner>; scope: UiDirtyScope }>(async capture => {
          try {
            await hopTrace.timeAsync("refresh", { instanceId: request.session.instanceId, scope: request.scope.kind }, () =>
              runUiRefreshPassRef.current(request.session, request.scope, request.extraInstances, request.replaceBodies, capture),
            );
          } finally {
            passIngressRef.current = null;
          }
        }, batches => {
          const owedEffects = batches[0]!;
          const effects = batches.flatMap(batch => batch.effects);
          void applyHostEffectsRef.current(effects, owedEffects.session, owedEffects.scope, owedEffects.owner).catch(logUnlessRetiredV1("refresh-owed host effects failed"));
        });
      },
      (owed, next) => {
        if (owed.session.pluginId !== next.session.pluginId || owed.session.instanceId !== next.session.instanceId) return next;
        return {
          session: next.session,
          scope: mergeUiDirtyScopeV1(owed.scope, next.scope),
          extraInstances: next.extraInstances ?? owed.extraInstances,
          replaceBodies: owed.replaceBodies || next.replaceBodies,
          hostInputs: owed.hostInputs || next.hostInputs,
        };
      },
      () => {},
      (running, next) =>
        uiRefreshAlreadyAnsweredV1(
          { instanceId: running.session.instanceId, scope: running.scope, replaceBodies: running.replaceBodies, ingressAtSubmit: passIngressRef.current },
          { instanceId: next.session.instanceId, scope: next.scope, replaceBodies: next.replaceBodies, hostInputs: next.hostInputs },
          guestIngressGenerationV1(next.session.instanceId),
        ),
      uiRefreshScreenTurnV1,
    );
  }
  const refreshUi = useCallback(
    async (nextSession: ActiveSession, scopeArg: UiDirtyScope = { kind: "full" }, extraInstancesOverride?: readonly ExtraWindowInstance[], replaceBodies = false, hostInputs = true, first = false) =>
      uiRefreshLaneRef.current!.request({ session: nextSession, scope: scopeArg, extraInstances: extraInstancesOverride, replaceBodies, hostInputs }, first),
    [],
  );
  refreshUiRef.current = refreshUi;
  useEffect(() => core.inputBarrier.publishedBy(() => uiRefreshLaneRef.current!.published()), [core.inputBarrier]);
  refreshDirectoryHomeRef.current = async (nextSession) => refreshUi(nextSession);

  useEffect(() => {
    const windowKinds = session?.app.windowKinds;
    if (!windowKinds) return;
    dispatch({
      type: "SET_SHELL_LAYOUT",
      value: (current) => (current ? retitleWindowLayoutNode(current, withLocalizedWindowKindLabels(windowKinds), extraWindowInstancesRef.current, uiTerminology, uiLocale, shellStateRef.current.layout.windowTitlesById, shellStateRef.current.windowUi.appLabelsOverlay) : current),
    });
    const live = sessionRef.current;
    if (live) void refreshUi(live, { kind: "full" }, undefined, true).catch(logUnlessRetiredV1("[os-shell] locale refresh failed"));
  }, [uiTerminology, uiLocale, refreshUi]);

  const windowKindLabelsKey = JSON.stringify(appLabelsOverlay.windowKindLabels);
  useEffect(() => {
    const windowKinds = sessionRef.current?.app.windowKinds;
    if (!windowKinds) return;
    dispatch({
      type: "SET_SHELL_LAYOUT",
      value: (current) => (current ? retitleWindowLayoutNode(current, withLocalizedWindowKindLabels(windowKinds), extraWindowInstancesRef.current, uiTerminology, uiLocale, shellStateRef.current.layout.windowTitlesById, shellStateRef.current.windowUi.appLabelsOverlay) : current),
    });
  }, [windowKindLabelsKey]);

  return {
    contributionsPublisherRef, publishContributions, mountedWindowIdsRef, unmountedSkippedWindowBodiesRef, shownPanelTabIdsRef, heldPanelBodiesRef, refreshUi
  };
}
//#endregion FrameworkOsShell
