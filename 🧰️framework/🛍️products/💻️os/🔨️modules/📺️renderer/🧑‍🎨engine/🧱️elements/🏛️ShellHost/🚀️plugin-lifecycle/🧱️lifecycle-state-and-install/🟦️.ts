/** 🧱️ The plugin lifecycle state, refs and effects and the plugin and hub document program install callbacks. */
import { useCallback, useEffect, useMemo, useRef, useState, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { readViteSEnv } from "../../🔐️identity-binding/🟦️.ts";
import { shellBrowserDocumentsV1 } from "../../../📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import { catalogPluginRegistryEntries, requiredDependencies, onDemandPluginEntries, createBundledPluginSource, createDevPluginSource, createExtensionSource, extensionRegistryFromCatalog, multiplexPluginSources, type PluginModuleAcquired, type PluginSource, resolvePlaygroundDefaultAppId, resolvePluginRegistryId } from "@semio-tech/framework";
import { DEV_STREAM_ROUTES } from "@semio-tech/framework/backbone";
import { resolveBootPrimaryAppV1 } from "../../🔀️surface-switch/🟦️.ts";
import { type UiStatus } from "@semio-tech/ui-react";
import { type LoadedProgramState, resolvePluginCanvasStatus } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { upsertLoadedProgramV1 } from "../../../🐚️Shell/♻️slice-reducers/🟦️.ts";
import type { ViewModel } from "../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import { EMPTY_APP_LABELS_OVERLAY, shellLabel } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { applyFrameworkLayoutSeed, loadPluginModuleResilient, preparePluginModuleResilient, pluginInstallProgressTotalV1, pluginModuleStoreNoticeTextV1, pluginShouldEstablishSession, type PluginInstallOutcome } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { buildSpacePanelState, panelJsonFromState } from "../../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import { pluginActorTraps, PluginBootShardLostError, type PluginWasmHandle } from "../../../🔌️PluginRuntime/🟦️.tsx";
import { isShardLostError } from "@semio-tech/framework/actor/shard-client/heartbeat";
import { streamMuxWatchV1 } from "@semio-tech/framework/io/stream-mux";
import type { HubPluginSourceV1 } from "@semio-tech/framework/plugin-module/hub-source/port";
import { hubCatalogClosureV1, hubCatalogOwnerOfDialectV1, hubProgramIdV1, hubProgramReuseMatchesV1 } from "@semio-tech/framework/plugin-module/hub-source/resolution";
import type { TrustedPluginModuleIndexEntryV1 } from "@semio-tech/framework/plugin-module";
import { resolveRequiredHostApps } from "../../🪪️host-bootstrap/🟦️.tsx";
import { commandStallWatch, registerProgramExtensionV1 } from "../../../🔌️PluginRuntime/🟦️.tsx";
import { seededActiveWindowId } from "../../🎚️shell-model/🟦️.tsx";
import { announcedPageStreams } from "../../🔐️identity-binding/🟦️.ts";
import { requiredHostPanelLeafId, withLocalizedWindowKindLabels } from "../../🧱️built-node-stores/🟦️.ts";
import { admitsPluginCandidate, localPluginDependencyNodes, reservePluginPrerequisites, withPluginDependency, pluginSuppressionFor, acquiredPluginSourcesV1, type PluginSelectionIntent } from "../candidate-dependencies.ts";
import type { ShellCoreAfterDirectoryAndRoute } from "../../🛂️directory-route/🟦️.ts";

/**
 * 🗃 Binds the shell core, the plugin lifecycle refs and the effects that keep them current.
 *
 * 🚑️ A LIVE session whose worker was taken down is recoverable exactly the way a killed boot is:
 * `ShardClient.rebuild` has already replaced the worker and `PluginRuntime` has already retired the
 * dead instance's bookkeeping (see `onPluginInstancesLost`), so a fresh `createApp` on the rebuilt
 * shard re-opens the document and the session continues.
 *
 * Without this the shard restore brought the ACTOR back and nothing else: the guest returned empty,
 * every later command page failed its liveness check with `plugin.command-page-invalid`, and the
 * session was dead until the user reloaded — measured on 2026-09-12 after a 16 s `brep.bool.cut`
 * tripped the watchdog (ticket 26/09/09/PROCEDURAL-3D-END-TO-END,
 * `📓️extension-evaluate-budget-2026-09-12.md`).
 *
 * If the rebuild ALSO fails there is nothing left to try in-page, so the shell says so in the
 * user's own language rather than leaving a session that answers nothing.
 */
export function usePluginLifecycleState({ core }: { readonly core: ShellCoreAfterDirectoryAndRoute }) {
  const {
    catalog, pluginFilter, appId, appRole, hostConfig, hostMode, dispatch, pluginStatusById, pluginSupervisorById,
    session, error, contributorInstancesRef, extraWindowCounterRef, extraWindowInstancesRef, rememberOpenSpaceId,
    openInstanceIdRef, sessionRef, shellRouteLedgerRef, backboneWorkerRef, hubEnv, directoryHomeOwnerRef, uiLocaleRef,
    uiTerminologyRef, retireDirectoryHomeOwner, showTransientNoticeRef, extensionFetchAbortRef, loadedPluginsRef,
    pluginModuleUrlByIdRef, pluginArtifactRebuiltAtRef, recordPluginArtifactRebuiltAt, pluginOpInFlightRef,
    pluginInstallAbortsRef, pluginInstallProgressById, notePluginInstallProgress, registry, hostPorts
  } = core;
  const extensionRoute = hostPorts?.pluginDistribution?.extensionRoute;
  const extensionStoreUrl = (suffix: string): string => {
    if (extensionRoute === undefined) throw new Error("extension-route-absent: the composition root supplied no plugin distribution port");
    return `${extensionRoute}${suffix}`;
  };
  //#region 🔌️PluginRuntime
  /** 🔌️ The one registry entry the shell must have loaded before it can create a session — the studio
   * host plugin (`hostConfig.pluginId`) in studio mode, otherwise the resolved single-app variant.
   * Every other registry entry streams in independently and is never fatal to boot. */
  const primaryPluginId = useMemo(() => hostConfig?.pluginId ?? (pluginFilter ? resolvePluginRegistryId(catalog, pluginFilter) : undefined) ?? registry[0]?.pluginId, [catalog, hostConfig, pluginFilter, registry]);
  const shellPluginCanvasStatus = useMemo((): UiStatus | undefined => {
    return resolvePluginCanvasStatus(!!session, error, primaryPluginId ? pluginStatusById[primaryPluginId] : undefined, primaryPluginId ? pluginSupervisorById[primaryPluginId] : undefined);
  }, [session, error, primaryPluginId, pluginStatusById, pluginSupervisorById]);
  /** 🌎️ A shell with a hub installs a module this device does not serve from the hub's trusted catalog into its
   * persisted plugin module store (the plugin distribution port's hub source); `null` without a hub. Its notices reach the person
   * through the shell's own transient notice, in their language. */
  const hubPluginSource: HubPluginSourceV1 | null = useMemo(
    () =>
      hubEnv
        ? hostPorts?.pluginDistribution?.hubPluginSource({
            onNotice: (notice) => showTransientNoticeRef.current(pluginModuleStoreNoticeTextV1(notice, uiLocaleRef.current), notice.kind === "quota-exceeded" ? "error" : "info", `plugin-module-store.${notice.kind}`),
          }) ?? null
        : null,
    [hubEnv, hostPorts?.pluginDistribution],
  );
  /** 🔌️ Dev hosts stream availability on the page's stream channel (`DEV_STREAM_ROUTES`, one WebSocket for every stream of
   * the page and its workers, never an HTTP/1.1 connection held per stream); shipped static bundles replay one immediate
   * `snapshot` per tree ({@link createBundledPluginSource}) so dependency contributors install without
   * Vite middleware; of the extensions only those that contribute to a running program are announced, and announcing one
   * reads its descriptor, not its code. The modules staged beside the shell answer first; the hub source answers what this
   * device does not serve — local-first, and only when something opens it: the hub source announces nothing. */
  const extensionRegistry = useMemo(() => extensionRegistryFromCatalog(catalog), [catalog]);
  const pluginSource: PluginSource = useMemo(() => {
    const installed = [...registry, ...catalogPluginRegistryEntries(catalog).filter(entry => !registry.some(boot => boot.pluginId === entry.pluginId))];
    const local = import.meta.env.PROD
      ? [createBundledPluginSource(installed, registry), createBundledPluginSource(extensionRegistry, onDemandPluginEntries(extensionRegistry, registry))]
      : [
          createDevPluginSource(installed, streamMuxWatchV1(announcedPageStreams(), DEV_STREAM_ROUTES.pluginModules)),
          createExtensionSource(catalog, streamMuxWatchV1(announcedPageStreams(), DEV_STREAM_ROUTES.extensionModules)),
        ];
    return multiplexPluginSources(...local, ...(hubPluginSource ? [hubPluginSource] : []));
  }, [catalog, extensionRegistry, registry, hubPluginSource]);

  /** 🔌️ Recreates the primary session instance for `handle` — the exact `hostConfig`/non-studio
   * app-resolution logic the boot effect used to run once inline, now shared with `reloadPlugin` so a
   * hot-swap of the session-owning plugin re-establishes the session the same way boot does.
   *
   * 🗣️ Locale and terminology are read through their refs, and are deliberately NOT dependencies. They
   * only label the layout SEED, i.e. they matter at the instant a session is established — which is
   * exactly what a ref answers — while an already-established session's baked-in titles are kept in the
   * current language by the retitle effect below (`syncShellLabelLocale`'s neighbour). Depending on them
   * reactively made this callback's identity change on every language switch, which propagated through
   * `installPlugin`/`reloadPlugin` into the `PluginSource` subscription effect's dep array; that effect's
   * re-run opens a FRESH `EventSource`, whose connect-time `snapshot` replays every already-built plugin
   * as a hot-swap, and a hot-swap of the session-owning plugin destroys the live instance —
   * `actor-activation.revoked` followed by `no channel for instance N` for everything still addressed to
   * it (ticket 26/09/02 wave B38 §1.7, fixed in wave B40). A UI-language change is a view-context
   * update; it must never reach the plugin install graph. */
  const establishPrimarySession = useCallback(
    async (handle: PluginWasmHandle) => {
      const manifest = handle.manifest;
      if (hostConfig) {
        const hostApps = resolveRequiredHostApps(manifest.apps, hostConfig);
        const sApp = hostApps.landing;
        const panelState = buildSpacePanelState([], requiredHostPanelLeafId(hostApps.host));
        const instanceId = await handle.createApp(sApp.id);
        rememberOpenSpaceId(null);
        openInstanceIdRef.current = null;
        shellRouteLedgerRef.current.invalidate();
        const viewState: ViewModel = { activeModeId: sApp.defaultModeId ?? sApp.modes[0]?.id, panelJson: panelJsonFromState(panelState) };
        const seeded = applyFrameworkLayoutSeed(sApp.defaultLayout, withLocalizedWindowKindLabels(sApp.windowKinds), EMPTY_APP_LABELS_OVERLAY, uiTerminologyRef.current, uiLocaleRef.current);
        extraWindowInstancesRef.current = seeded.extraInstances;
        extraWindowCounterRef.current = seeded.extraInstances.length;
        dispatch({ type: "SET_SESSION", value: { pluginId: handle.pluginId, instanceId, app: sApp, viewState } });
        dispatch({ type: "SET_EXTRA_WINDOW_INSTANCES", value: seeded.extraInstances });
        dispatch({ type: "SET_SHELL_LAYOUT", value: seeded.modeLayout });
        dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: seededActiveWindowId(seeded.modeLayout) });
        dispatch({ type: "SET_ERROR", value: null });
        return;
      }
      const defaultAppId = pluginFilter ? resolvePlaygroundDefaultAppId(catalog, pluginFilter) : undefined;
      const primaryApp = resolveBootPrimaryAppV1(manifest.apps, appId, defaultAppId, appRole);
      if (appId !== undefined && primaryApp === undefined) {
        throw new Error(`primary plugin ${handle.pluginId} does not declare pinned app ${appId}`);
      }
      if (!primaryApp) return;
      const opened = await core.documents.shellBrowserStartupV1(core.scope.ownsPage && shellBrowserDocumentsV1(readViteSEnv("VITE_S_BROWSER_STORE"), core.localDataDir), handle, primaryApp, manifest.apps, uiLocaleRef.current);
      const bootApp = opened?.app ?? primaryApp;
      const instanceId = opened?.instanceId ?? await handle.createApp(primaryApp.id);
      const seeded = applyFrameworkLayoutSeed(bootApp.defaultLayout, withLocalizedWindowKindLabels(bootApp.windowKinds), EMPTY_APP_LABELS_OVERLAY, uiTerminologyRef.current, uiLocaleRef.current);
      extraWindowInstancesRef.current = seeded.extraInstances;
      extraWindowCounterRef.current = seeded.extraInstances.length;
      dispatch({
        type: "SET_SESSION",
        value: { pluginId: handle.pluginId, instanceId, app: bootApp, viewState: { activeModeId: bootApp.defaultModeId ?? bootApp.modes[0]?.id }, ...(opened === null ? {} : { documentInitialized: true }) },
      });
      dispatch({ type: "SET_EXTRA_WINDOW_INSTANCES", value: seeded.extraInstances });
      dispatch({ type: "SET_SHELL_LAYOUT", value: seeded.modeLayout });
      dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: seededActiveWindowId(seeded.modeLayout) });
      dispatch({ type: "SET_ERROR", value: null });
    },
    [catalog, hostConfig, appId, appRole, pluginFilter, rememberOpenSpaceId],
  );

  /** 🚑️ ONE watchdog kill must not be a fatal boot. Losing the shard that was running the primary
   * plugin's first turn is a recoverable event by construction — `ShardClient.rebuild` has already
   * replaced the worker and `ActivationRegistry.handleShardLost` has already bumped and resumed every
   * actor that was on it — so the session is established once more against the rebuilt shard before
   * anything is reported. Only a SECOND loss is real, and it fails as a typed
   * {@link PluginBootShardLostError} (`plugin.boot.shard-lost`) that names the cause instead of
   * surfacing a bare `shard 0 terminated`. Every other boot error propagates untouched and unretried. */
  const establishPrimaryWithShardRetry = useCallback(
    async (handle: PluginWasmHandle): Promise<void> => {
      try {
        await establishPrimarySession(handle);
      } catch (bootError) {
        if (!isShardLostError(bootError)) throw bootError;
        try {
          await establishPrimarySession(handle);
        } catch (retryError) {
          if (!isShardLostError(retryError)) throw retryError;
          throw new PluginBootShardLostError(handle.pluginId, retryError);
        }
      }
    },
    [establishPrimarySession],
  );

  useEffect(() => pluginActorTraps.subscribe(({ pluginId }) => dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId, value: "crashed" })), [dispatch]);

  return { pluginOpInFlightRef, loadedPluginsRef, hubPluginSource, registry, pluginSource, dispatch, pluginInstallAbortsRef, notePluginInstallProgress, pluginModuleUrlByIdRef, recordPluginArtifactRebuiltAt, primaryPluginId, sessionRef, establishPrimaryWithShardRetry, appId, pluginStatusById, pluginInstallProgressById, extensionRegistry, directoryHomeOwnerRef, backboneWorkerRef, retireDirectoryHomeOwner, contributorInstancesRef, hostMode, establishPrimarySession, pluginArtifactRebuiltAtRef, catalog, uiLocaleRef, uiTerminologyRef, extraWindowInstancesRef, extensionStoreUrl, extensionFetchAbortRef, extensionRoute, shellPluginCanvasStatus };
}

/** 📥 Builds the install plugin callback and the hub document program install callbacks. */
export function usePluginInstallCallbacks({ pluginOpInFlightRef, loadedPluginsRef, hubPluginSource, registry, pluginSource, dispatch, pluginInstallAbortsRef, notePluginInstallProgress, pluginModuleUrlByIdRef, recordPluginArtifactRebuiltAt, primaryPluginId, sessionRef, establishPrimaryWithShardRetry, appId, pluginStatusById, pluginInstallProgressById, extensionRegistry, suppressedPluginIdsRef }: Pick<ReturnType<typeof usePluginLifecycleState>, "pluginOpInFlightRef" | "loadedPluginsRef" | "hubPluginSource" | "registry" | "pluginSource" | "dispatch" | "pluginInstallAbortsRef" | "notePluginInstallProgress" | "pluginModuleUrlByIdRef" | "recordPluginArtifactRebuiltAt" | "primaryPluginId" | "sessionRef" | "establishPrimaryWithShardRetry" | "appId" | "pluginStatusById" | "pluginInstallProgressById" | "extensionRegistry"> & { readonly suppressedPluginIdsRef: { current: Set<string> } }) {
  /** 🔌️ Installs a registry entry that isn't loaded yet: acquires its module (worker-backed, refcounted
   * — see `acquirePluginModule`), upserts it into `loadedPlugins`, and — if this is the primary plugin
   * and no session exists yet — establishes the session. Shared by the boot effect (primary plugin
   * only) and the `PluginSource` subscription effect (every other plugin, as its build lands).
   * `loadedPluginsRef` advances with the upsert, not a render later, so a caller that awaited this install
   * (an opening that first installs its kind's owner) routes over the set that already holds it. */
  const installPlugin = useCallback(
    async (pluginId: string, rebuiltAt?: number, signal?: AbortSignal, options: PluginSelectionIntent & { readonly recordArtifact?: boolean; readonly allowUnlisted?: boolean } = {}): Promise<PluginInstallOutcome> => {
      const { recordArtifact = true, ...intent } = options;
      const { allowUnlisted = false } = intent;
      const suppression = pluginSuppressionFor(suppressedPluginIdsRef.current, intent);
      let acquiredSources = intent.acquiredSources;
      const stillEligible = (): boolean => intent.isSelectionCurrent?.([pluginId], acquiredSources) !== false && (!intent.selectedPluginIds || !suppression.has(pluginId));
      if (pluginOpInFlightRef.current.has(pluginId)) return "in-flight";
      if (loadedPluginsRef.current.some((entry) => entry.handle.pluginId === pluginId)) return "already-loaded";
      if (!stillEligible()) return "failed";
      pluginOpInFlightRef.current.add(pluginId);
      const abort = new AbortController();
      const cancel = (): void => abort.abort(signal?.reason);
      if (signal?.aborted) cancel(); else signal?.addEventListener("abort", cancel, { once: true });
      pluginInstallAbortsRef.current.set(pluginId, abort);
      let candidate: PluginWasmHandle | null = null;
      let published = false;
      try {
        abort.signal.throwIfAborted();
        if (!allowUnlisted) await hubPluginSource?.ready().catch((error: unknown) => console.warn("plugin module store unavailable", error));
        abort.signal.throwIfAborted();
        const entry = allowUnlisted ? undefined : registry.find((candidate) => candidate.pluginId === pluginId) ?? (await pluginSource.list(abort.signal).catch(() => [])).find((candidate) => candidate.pluginId === pluginId);
        abort.signal.throwIfAborted();
        if (!allowUnlisted && !entry) return "missing-registry";
        dispatch({ type: "SET_PLUGIN_STATUS", pluginId, value: "installing" });
        let acquired: PluginModuleAcquired;
        try {
          const expected = intent.announcedModule?.pluginId === pluginId ? intent.announcedModule : undefined;
          acquired = await pluginSource.acquireModule(pluginId, rebuiltAt, {
            signal: abort.signal,
            onProgress: (progress) => notePluginInstallProgress(pluginId, progress),
            ...(expected ? { expectedModuleUrl: expected.moduleUrl } : {}),
          });
        } catch (error) {
          if (abort.signal.aborted) console.debug(`plugin install cancelled ${pluginId}`);
          else console.error("program module unavailable", pluginId, error);
          dispatch({ type: "SET_PLUGIN_STATUS", pluginId, value: "failed" });
          dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId, value: "crashed" });
          return "failed";
        }
        const prepared = await preparePluginModuleResilient(pluginId, acquired.moduleUrl, abort.signal);
        candidate = prepared?.handle ?? null;
        if (!candidate) {
          dispatch({ type: "SET_PLUGIN_STATUS", pluginId, value: "failed" });
          dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId, value: "crashed" });
          return "failed";
        }
        acquiredSources = acquiredPluginSourcesV1([{ acquired, handle: candidate }], intent.acquiredSources);
        for (const dependency of requiredDependencies(candidate.manifest)) {
          abort.signal.throwIfAborted();
          if (suppression.has(dependency.pluginId)) throw new Error(`program ${pluginId} dependency ${dependency.pluginId} is suppressed`);
          if (loadedPluginsRef.current.some(entry => entry.handle.pluginId === dependency.pluginId)) continue;
          const admitted = await withPluginDependency(pluginOpInFlightRef.current, pluginId, dependency.pluginId, async () => {
            const outcome = await installPlugin(dependency.pluginId, undefined, abort.signal, { ...intent, acquiredSources });
            if (outcome === "in-flight") {
              await pluginOpInFlightRef.current.waitForRelease(dependency.pluginId, abort.signal);
              abort.signal.throwIfAborted();
              return loadedPluginsRef.current.some(entry => entry.handle.pluginId === dependency.pluginId);
            }
            return outcome === "loaded" || outcome === "already-loaded";
          });
          if (!admitted) throw new Error(`program ${pluginId} dependency ${dependency.pluginId} is unavailable`);
        }
        abort.signal.throwIfAborted();
        const handle = candidate;
        const candidateNode = { pluginId, version: handle.manifest.version, dependencies: handle.manifest.dependencies };
        const activeNodes = localPluginDependencyNodes(loadedPluginsRef.current);
        if (!admitsPluginCandidate(candidateNode, activeNodes)) throw new Error(`program ${pluginId} has unsatisfied dependencies`);
        const releasePrerequisites = reservePluginPrerequisites(pluginOpInFlightRef.current, candidateNode, activeNodes, suppression);
        if (!releasePrerequisites) throw new Error(`program ${pluginId} has busy dependencies`);
        try {
          abort.signal.throwIfAborted();
          if (!stillEligible()) {
            dispatch({ type: "SET_PLUGIN_STATUS", pluginId, value: "available" });
            return "failed";
          }
          prepared!.publish();
          published = true;
          loadedPluginsRef.current = upsertLoadedProgramV1(loadedPluginsRef.current, { handle, manifest: handle.manifest });
          if (!intent.selectedPluginIds || intent.selectedPluginIds.has(pluginId)) suppressedPluginIdsRef.current.delete(pluginId);
        } finally {
          releasePrerequisites();
        }
        pluginModuleUrlByIdRef.current.set(pluginId, acquired.moduleUrl);
        if (recordArtifact) recordPluginArtifactRebuiltAt(pluginId, acquired.rebuiltAt);
        dispatch({ type: "UPSERT_LOADED_PLUGIN", value: { handle, manifest: handle.manifest } });
        dispatch({ type: "SET_PLUGIN_STATUS", pluginId, value: "loaded" });
        dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId, value: "loaded" });
        const shouldEstablish = pluginShouldEstablishSession(pluginId, primaryPluginId, sessionRef.current !== null);
        if (shouldEstablish) {
          try {
            await establishPrimaryWithShardRetry(handle);
            dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId, value: "running" });
          } catch (bootError) {
            console.error("Framework OS boot failed", bootError);
            dispatch({ type: "SET_ERROR", value: bootError instanceof Error ? bootError.message : String(bootError) });
            return "failed";
          }
        }
        return "loaded";
      } catch (error) {
        if (!abort.signal.aborted) console.error("program install failed", pluginId, error);
        if (!published) {
          dispatch({ type: "SET_PLUGIN_STATUS", pluginId, value: "failed" });
          dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId, value: "crashed" });
        }
        return "failed";
      } finally {
        if (candidate && !published) await candidate.dispose().catch(error => console.warn(`plugin ${pluginId} candidate cleanup failed`, error));
        signal?.removeEventListener("abort", cancel);
        pluginOpInFlightRef.current.delete(pluginId);
        notePluginInstallProgress(pluginId, null);
        if (pluginInstallAbortsRef.current.get(pluginId) === abort) pluginInstallAbortsRef.current.delete(pluginId);
      }
    },
    [registry, pluginSource, hubPluginSource, primaryPluginId, establishPrimaryWithShardRetry, appId, recordPluginArtifactRebuiltAt, notePluginInstallProgress],
  );

  /** 🎬️ Every plugin whose install is running right now, from the SAME `"installing"` status the
   * install path already dispatches — no second notion of "an install is happening" to keep in sync. */
  const installingPluginIds = useMemo(() => Object.keys(pluginStatusById).filter((pluginId) => pluginStatusById[pluginId] === "installing").sort(), [pluginStatusById]);
  const pluginInstallProgress = useMemo(() => pluginInstallProgressTotalV1(pluginInstallProgressById, installingPluginIds), [pluginInstallProgressById, installingPluginIds]);

  /** 🛑️ Stops every install currently in flight — what the install band's one cancel control does.
   * Each aborted load settles as a refusal through `loadPluginModuleResilient`'s own `null`, so the
   * plugin lands in `"failed"` exactly as any other refused install would, with no second path. */
  const cancelPluginInstalls = useCallback(() => {
    for (const abort of pluginInstallAbortsRef.current.values()) abort.abort();
  }, []);

  /** ⏱️ Every command turn holding its program's lane past the stall bound (`⏱️command-stall`), with a once-a-second clock
   * while any is held so the band's seconds count up; its cancel rejects that turn and releases the lane. */
  const commandStalls = useSyncExternalStore(commandStallWatch.subscribe, commandStallWatch.stalls);
  const [commandStallClockMs, setCommandStallClockMs] = useState(() => performance.now());
  useEffect(() => {
    if (commandStalls.length === 0) return;
    setCommandStallClockMs(performance.now());
    const timer = setInterval(() => setCommandStallClockMs(performance.now()), 1_000);
    return () => clearInterval(timer);
  }, [commandStalls.length]);

  /** 🌎️ Installs one module of a catalog generation as a hub program (`🌎️hub-source/🔍️resolution`) — from the store, this
   * device's byte-identical staged module, or the hub — with the same install band, byte progress and cancel as every
   * other install, and loads it beside the device's own program of that plugin. Concurrent openings join one install. */
  const hubProgramInstallsRef = useRef(new Map<string, Promise<LoadedProgramState | null>>());
  const installHubProgram = useCallback(
    (generationId: string, entry: TrustedPluginModuleIndexEntryV1, peers: Readonly<Record<string, string>>): Promise<LoadedProgramState | null> => {
      const programId = hubProgramIdV1(entry.pluginId, entry.bundleSha256);
      const requested = { pluginId: entry.pluginId, generationId, bundleSha256: entry.bundleSha256, peers };
      const matches = (state: LoadedProgramState | null) => state !== null && hubProgramReuseMatchesV1(state.catalogModule, requested);
      const loaded = loadedPluginsRef.current.find((candidate) => candidate.handle.pluginId === programId);
      if (loaded !== undefined) return Promise.resolve(matches(loaded) ? loaded : null);
      const running = hubProgramInstallsRef.current.get(programId);
      if (running !== undefined) return running.then((state) => matches(state) ? state : null);
      const install = (async (): Promise<LoadedProgramState | null> => {
        if (hubPluginSource === null) return null;
        dispatch({ type: "SET_PLUGIN_STATUS", pluginId: programId, value: "installing" });
        const abort = new AbortController();
        pluginInstallAbortsRef.current.set(programId, abort);
        try {
          const staged = registry.find((candidate) => candidate.pluginId === entry.pluginId) ?? extensionRegistry.find((candidate) => candidate.pluginId === entry.pluginId);
          const program = await hubPluginSource.installProgram(generationId, entry, staged?.moduleUrl ?? null, { signal: abort.signal, onProgress: (progress) => notePluginInstallProgress(programId, progress) });
          const handle = await loadPluginModuleResilient(programId, program.moduleUrl, abort.signal, entry.pluginId);
          if (!handle) {
            dispatch({ type: "SET_PLUGIN_STATUS", pluginId: programId, value: "failed" });
            return null;
          }
          const state: LoadedProgramState = { handle, manifest: handle.manifest, catalogModule: { pluginId: entry.pluginId, generationId, bundleSha256: entry.bundleSha256, source: program.source, peers } };
          console.info(`[os-shell] hub program ${programId} of generation ${generationId} loaded from ${program.source}`);
          loadedPluginsRef.current = upsertLoadedProgramV1(loadedPluginsRef.current, state);
          dispatch({ type: "UPSERT_LOADED_PLUGIN", value: state });
          dispatch({ type: "SET_PLUGIN_STATUS", pluginId: programId, value: "loaded" });
          return state;
        } catch (error) {
          if (abort.signal.aborted) console.debug(`hub program install cancelled ${programId}`);
          else console.error("hub program unavailable", programId, error);
          dispatch({ type: "SET_PLUGIN_STATUS", pluginId: programId, value: "failed" });
          return null;
        } finally {
          notePluginInstallProgress(programId, null);
          if (pluginInstallAbortsRef.current.get(programId) === abort) pluginInstallAbortsRef.current.delete(programId);
        }
      })();
      hubProgramInstallsRef.current.set(programId, install);
      void install.finally(() => {
        if (hubProgramInstallsRef.current.get(programId) === install) hubProgramInstallsRef.current.delete(programId);
      });
      return install;
    },
    [hubPluginSource, registry, extensionRegistry, notePluginInstallProgress],
  );

  /** 🌎️ The program a hub document of `artifactKind` runs on: the hub catalog's current generation names the package
   * that opens the kind; that package and its same-generation closure (dependencies, extensions) are installed as hub
   * programs, dependencies first, and every extension is indexed under its parent program before anything activates.
   * `null` while the hub is unreachable, when no single package opens the kind, or when an install fails. */
  const installHubDocumentProgram = useCallback(
    async (artifactKind: string): Promise<LoadedProgramState | null> => {
      if (hubPluginSource === null) return null;
      const index = await hubPluginSource.catalog(new AbortController().signal);
      if (index === null) return null;
      const owner = hubCatalogOwnerOfDialectV1(index, artifactKind);
      const closure = owner === null ? null : hubCatalogClosureV1(index, owner.pluginId);
      if (owner === null || closure === null) return null;
      const peers: Readonly<Record<string, string>> = Object.freeze(Object.fromEntries(closure.map((entry) => [entry.pluginId, hubProgramIdV1(entry.pluginId, entry.bundleSha256)])));
      for (const entry of closure) if ((await installHubProgram(index.generationId, entry, peers)) === null) return null;
      const current = await hubPluginSource.catalog(new AbortController().signal);
      if (current === null || current.generationId !== index.generationId) return null;
      const currentOwner = hubCatalogOwnerOfDialectV1(current, artifactKind);
      const currentClosure = currentOwner === null ? null : hubCatalogClosureV1(current, currentOwner.pluginId);
      if (currentOwner?.pluginId !== owner.pluginId || currentClosure === null || currentClosure.length !== closure.length) return null;
      const currentEntries = new Map(currentClosure.map((entry) => [entry.pluginId, entry] as const));
      if (closure.some((entry) => {
        const candidate = currentEntries.get(entry.pluginId);
        return candidate === undefined || candidate.bundleSha256 !== entry.bundleSha256 || candidate.extendsPluginId !== entry.extendsPluginId || candidate.dependencies.length !== entry.dependencies.length || entry.dependencies.some((dependency, index) => {
          const candidateDependency = candidate.dependencies[index];
          return candidateDependency?.pluginId !== dependency.pluginId || candidateDependency?.version !== dependency.version;
        });
      })) return null;
      for (const entry of closure) {
        const state = loadedPluginsRef.current.find((candidate) => candidate.handle.pluginId === peers[entry.pluginId]);
        if (!hubProgramReuseMatchesV1(state?.catalogModule, { pluginId: entry.pluginId, generationId: index.generationId, bundleSha256: entry.bundleSha256, peers })) return null;
        if (entry.extendsPluginId !== null && peers[entry.extendsPluginId] === undefined) return null;
      }
      for (const entry of closure) if (entry.extendsPluginId !== null) registerProgramExtensionV1(peers[entry.extendsPluginId]!, peers[entry.pluginId]!);
      return loadedPluginsRef.current.find((candidate) => candidate.handle.pluginId === peers[owner.pluginId]) ?? null;
    },
    [hubPluginSource, installHubProgram],
  );
  return { installPlugin, installingPluginIds, pluginInstallProgress, cancelPluginInstalls, commandStalls, commandStallClockMs, installHubDocumentProgram };
}
