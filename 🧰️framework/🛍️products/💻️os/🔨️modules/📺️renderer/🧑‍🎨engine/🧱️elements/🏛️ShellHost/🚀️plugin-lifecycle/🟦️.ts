/** 🚀️ Primary session establishment, plugin install, reload and uninstall, hub program installs and the extension ledger with its install, uninstall and enable operations.
 *
 * 🧱️ Child hook module of {@link ../🟦️.tsx | ShellHost}: `usePluginLifecycle` runs the original statements in order and returns the bindings later hooks and the render read; the parent merges them into the shared core object.
 */

// #region 🔌️Adapters
import type { ShellCoreAfterDirectoryAndRoute } from "../🛂️directory-route/🟦️.ts";
import { usePluginInstallCallbacks, usePluginLifecycleState } from "./🧱️lifecycle-state-and-install/🟦️.ts";
import { useOnDemandActivation } from "./⏳️on-demand-activation/🟦️.ts";
import { useExtensionCallbacks, usePluginReloadCallbacks } from "./🔄️reload-and-extension-callbacks/🟦️.ts";
import { useCallback, useLayoutEffect, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { catalogPluginRegistryEntries, requiredDependencies, type PluginRegistryEntry } from "@semio-tech/framework";
import { planPluginGroupLoad, planPluginGroupUnload, planPluginGroupReloadBlocked } from "./group-plan.ts";
import { captureProgramRetirementOwnersV1 } from "../🚪️program-retirement/🟦️.ts";
import { pluginHandleHasActiveWorkV1 } from "../../🔌️PluginRuntime/🧩️module-loader/🟦️.ts";
import { runGroupSteps } from "./group-steps.ts";
import { pluginSuppressionFor, type AcquiredPluginSourceV1, type PluginSelectionCurrentV1 } from "./candidate-dependencies.ts";
import { listGroupEntries, mergeDiscoveredGroupEntries, pluginGroupEntries, sameGroupSourceUrlV1 } from "./group-entries.ts";
import type { LoadedProgramState } from "../../🐚️Shell/📦️program-sessions/🟦️.ts";
// #endregion 🔌️Adapters

export type ShellCoreAfterPluginLifecycle = ShellCoreAfterDirectoryAndRoute & ReturnType<typeof usePluginLifecycle>;
export function usePluginLifecycle(core: ShellCoreAfterDirectoryAndRoute) {
  const suppressedPluginIdsRef = useRef(new Set<string>());
  const provisionalGroupSuppressionRef = useRef(new Set<string>());
  const pendingRetiredGroupEntriesRef = useRef(new Map<string, PluginRegistryEntry>());
  const pendingGroupModuleUrlsRef = useRef(new Map<string, string | null>());
  const groupOperationRef = useRef<{ controller: AbortController; withdrawn: Set<string>; builds: Map<string, Map<string | undefined, number>> } | null>(null);
  const groupRefreshAbortRef = useRef<AbortController | null>(null);
  const discoveredGroupEntriesRef = useRef<ReturnType<typeof catalogPluginRegistryEntries>>([]);
  const [discoveredGroupEntries, setDiscoveredGroupEntries] = useState<ReturnType<typeof catalogPluginRegistryEntries>>([]);
  const [groupRefreshState, setGroupRefreshState] = useState<"loading" | "failed" | "complete" | "cancelled" | null>(null);
  const retainedGroupEntriesRef = useRef<ReturnType<typeof catalogPluginRegistryEntries>>([]);
  const pendingGroupEntriesRef = useRef(new Set<string>());
  const [retainedGroupEntries, setRetainedGroupEntries] = useState<ReturnType<typeof catalogPluginRegistryEntries>>([]);
  const [groupProgress, setGroupProgress] = useState<{ readonly tag: string; readonly completed: number; readonly total: number } | null>(null);
  const [groupResult, setGroupResult] = useState<{ readonly tag: string; readonly completed: number; readonly total: number; readonly outcome: "complete" | "failed" | "refused" | "cancelled"; readonly pluginId?: string; readonly blocked: readonly string[] } | null>(null);
  const { pluginOpInFlightRef, loadedPluginsRef, hubPluginSource, registry, pluginSource, dispatch, pluginInstallAbortsRef, notePluginInstallProgress, pluginModuleUrlByIdRef, recordPluginArtifactRebuiltAt, primaryPluginId, sessionRef, establishPrimaryWithShardRetry, appId, pluginStatusById, pluginInstallProgressById, extensionRegistry, directoryHomeOwnerRef, backboneWorkerRef, retireDirectoryHomeOwner, contributorInstancesRef, hostMode, establishPrimarySession, pluginArtifactRebuiltAtRef, catalog, uiLocaleRef, uiTerminologyRef, extraWindowInstancesRef, extensionStoreUrl, extensionFetchAbortRef, extensionRoute, shellPluginCanvasStatus } = usePluginLifecycleState({ core });
  const groupAuthorityRef = useRef({ catalog, pluginSource });
  useLayoutEffect(() => {
    if (groupAuthorityRef.current.pluginSource === pluginSource) {
      groupAuthorityRef.current.catalog = catalog;
      return;
    }
    groupAuthorityRef.current = { catalog, pluginSource };
    discoveredGroupEntriesRef.current = [];
    setDiscoveredGroupEntries([]);
    setGroupRefreshState(null);
    pendingGroupEntriesRef.current.clear();
    pendingRetiredGroupEntriesRef.current.clear();
    pendingGroupModuleUrlsRef.current.clear();
    retainedGroupEntriesRef.current = [];
    setRetainedGroupEntries([]);
    setGroupResult(null);
  }, [catalog, pluginSource]);
  const refreshPluginGroups = useCallback(async () => {
    const authority = groupAuthorityRef.current;
    if (authority.pluginSource !== pluginSource) return;
    groupRefreshAbortRef.current?.abort();
    const abort = new AbortController();
    groupRefreshAbortRef.current = abort;
    setGroupRefreshState("loading");
    try {
      const listed = await listGroupEntries(() => pluginSource.list(abort.signal), abort.signal);
      if (groupRefreshAbortRef.current !== abort || groupAuthorityRef.current !== authority) return;
      const available = new Map(listed.map(entry => [entry.pluginId, entry]));
      const announcements = pendingGroupModuleUrlsRef.current;
      for (const [id, url] of announcements) {
        const entry = available.get(id);
        if (url === null) {
          if (!groupOperationRef.current && !entry) announcements.delete(id);
          available.delete(id);
        } else if (sameGroupSourceUrlV1(entry?.moduleUrl, url)) {
          announcements.delete(id);
        }
      }
      const entries = [...available.values()];
      const residentIds = new Set(loadedPluginsRef.current.filter(entry => !entry.catalogModule).map(entry => entry.handle.pluginId));
      const retainedById = new Map(retainedGroupEntriesRef.current.filter(entry => sameGroupSourceUrlV1(available.get(entry.pluginId)?.moduleUrl, entry.moduleUrl) || residentIds.has(entry.pluginId)).map(entry => [entry.pluginId, entry]));
      for (const admitted of pendingRetiredGroupEntriesRef.current.values()) {
        const source = available.get(admitted.pluginId);
        if (sameGroupSourceUrlV1(source?.moduleUrl, admitted.moduleUrl) && !residentIds.has(admitted.pluginId)) retainedById.set(admitted.pluginId, admitted);
      }
      pendingRetiredGroupEntriesRef.current.clear();
      const retained = [...retainedById.values()];
      retainedGroupEntriesRef.current = retained;
      setRetainedGroupEntries(retained);
      discoveredGroupEntriesRef.current = [...entries];
      setDiscoveredGroupEntries([...entries]);
      setGroupRefreshState("complete");
    } catch {
      if (groupRefreshAbortRef.current === abort && groupAuthorityRef.current === authority) setGroupRefreshState(abort.signal.aborted ? "cancelled" : "failed");
    } finally { if (groupRefreshAbortRef.current === abort) groupRefreshAbortRef.current = null; }
  }, [pluginSource]);
  useLayoutEffect(() => {
    let subscribed = true;
    let refreshQueued = false;
    const unsubscribe = pluginSource.subscribe(event => {
      if (!subscribed) return;
      groupRefreshAbortRef.current?.abort();
      const builds = groupOperationRef.current?.builds;
      if (builds && event.kind !== "removed") {
        for (const update of event.kind === "snapshot" ? event.plugins : [event]) {
          if (typeof update?.pluginId !== "string") continue;
          const { pluginId, moduleUrl, rebuiltAt } = update;
          if (rebuiltAt === undefined || !Number.isSafeInteger(rebuiltAt) || rebuiltAt < 0) continue;
          const announced = builds.get(pluginId) ?? new Map<string | undefined, number>();
          if (rebuiltAt > (announced.get(moduleUrl) ?? -1)) announced.set(moduleUrl, rebuiltAt);
          builds.set(pluginId, announced);
        }
      }
      if (event.kind === "built") {
        if (event.moduleUrl !== undefined) pendingGroupModuleUrlsRef.current.set(event.pluginId, event.moduleUrl);
        else if (pendingGroupModuleUrlsRef.current.get(event.pluginId) === null) pendingGroupModuleUrlsRef.current.delete(event.pluginId);
      }
      if (event.kind === "removed") {
        groupOperationRef.current?.withdrawn.add(event.pluginId);
        pendingGroupModuleUrlsRef.current.set(event.pluginId, null);
        const discovered = discoveredGroupEntriesRef.current.filter(entry => entry.pluginId !== event.pluginId);
        if (discovered.length !== discoveredGroupEntriesRef.current.length) { discoveredGroupEntriesRef.current = discovered; setDiscoveredGroupEntries(discovered); }
        pendingGroupEntriesRef.current.delete(event.pluginId);
        pendingRetiredGroupEntriesRef.current.delete(event.pluginId);
        const retained = retainedGroupEntriesRef.current.filter(entry => entry.pluginId !== event.pluginId);
        if (retained.length !== retainedGroupEntriesRef.current.length) { retainedGroupEntriesRef.current = retained; setRetainedGroupEntries(retained); }
      }
      if (refreshQueued) return;
      refreshQueued = true;
      queueMicrotask(() => {
        refreshQueued = false;
        if (subscribed) void refreshPluginGroups();
      });
    });
    return () => {
      subscribed = false;
      groupOperationRef.current?.controller.abort();
      const pending = groupRefreshAbortRef.current;
      groupRefreshAbortRef.current = null;
      pending?.abort();
      unsubscribe();
    };
  }, [pluginSource, refreshPluginGroups]);
  const onManualPluginUnloaded = useCallback((id: string, retired?: LoadedProgramState) => {
    provisionalGroupSuppressionRef.current.delete(id);
    if (!retired || groupAuthorityRef.current.pluginSource !== pluginSource) return;
    const [admitted] = pluginGroupEntries([], [], [retired], pluginModuleUrlByIdRef.current);
    if (!admitted?.moduleUrl || !admitted.tags?.length) return;
    pendingRetiredGroupEntriesRef.current.set(id, admitted);
    void refreshPluginGroups();
  }, [pluginModuleUrlByIdRef, pluginSource, refreshPluginGroups]);
  const cancelPluginGroupRefresh = useCallback(() => groupRefreshAbortRef.current?.abort(), []);
  const { installPlugin, installingPluginIds, pluginInstallProgress, cancelPluginInstalls, commandStalls, commandStallClockMs, installHubDocumentProgram } = usePluginInstallCallbacks({ pluginOpInFlightRef, loadedPluginsRef, hubPluginSource, registry, pluginSource, dispatch, pluginInstallAbortsRef, notePluginInstallProgress, pluginModuleUrlByIdRef, recordPluginArtifactRebuiltAt, primaryPluginId, sessionRef, establishPrimaryWithShardRetry, appId, pluginStatusById, pluginInstallProgressById, extensionRegistry, suppressedPluginIdsRef });
  const { extensionTargetById, commitExtensionLedger, dispatchSpaceExtensionOp, reloadPlugin, reloadPluginGroup, uninstallPlugin, extensionLedger, extensionLedgerRef, extensionIdSet } = usePluginReloadCallbacks({ pluginOpInFlightRef, loadedPluginsRef, installPlugin, dispatch, pluginSource, sessionRef, directoryHomeOwnerRef, backboneWorkerRef, retireDirectoryHomeOwner, core, contributorInstancesRef, hostMode, suppressedPluginIdsRef, onManualPluginUnloaded, pluginModuleUrlByIdRef, recordPluginArtifactRebuiltAt, establishPrimarySession, primaryPluginId, pluginArtifactRebuiltAtRef, catalog, uiLocaleRef, uiTerminologyRef, extraWindowInstancesRef });
  const installRequestedPlugin = useCallback((pluginId: string, rebuiltAt?: number, signal?: AbortSignal) => {
    return installPlugin(pluginId, rebuiltAt, signal, { selectedPluginIds: new Set([pluginId]) });
  }, [installPlugin]);
  const { activateOnDemand, cancelOnDemand } = useOnDemandActivation({ core, installPlugin: installRequestedPlugin, suppressedPluginIdsRef });
  const { installExtension, installExtensionFromFile, uninstallExtension, setExtensionEnabled } = useExtensionCallbacks({ extensionStoreUrl, extensionFetchAbortRef, pluginOpInFlightRef, extensionTargetById, commitExtensionLedger, dispatchSpaceExtensionOp, extensionRoute, loadedPluginsRef, installPlugin, uninstallPlugin, showTransientNoticeRef: core.showTransientNoticeRef, uiLocaleRef });
  const changePluginGroup = useCallback(async (tag: string, action: "load" | "unload" | "reload") => {
    const authority = groupAuthorityRef.current;
    if (authority.pluginSource !== pluginSource || groupOperationRef.current) return;
    const abort = new AbortController();
    const withdrawn = new Set<string>();
    const builds = new Map<string, Map<string | undefined, number>>();
    groupOperationRef.current = { controller: abort, withdrawn, builds };
    const signal = abort.signal;
    let selected: string[] = [];
    const provisionalSuppression = provisionalGroupSuppressionRef.current;
    const retiredEntries: PluginRegistryEntry[] = [];
    const suppress = (id: string) => {
      if (suppressedPluginIdsRef.current.has(id)) return;
      suppressedPluginIdsRef.current.add(id);
      provisionalSuppression.add(id);
    };
    const releaseSuppression = (id: string) => {
      if (provisionalSuppression.delete(id)) suppressedPluginIdsRef.current.delete(id);
    };
    const availableEntries = () => pluginGroupEntries(catalogPluginRegistryEntries(groupAuthorityRef.current.catalog), mergeDiscoveredGroupEntries(retainedGroupEntriesRef.current, discoveredGroupEntriesRef.current), [], pluginModuleUrlByIdRef.current);
    const groupEntries = (available = availableEntries()) => pluginGroupEntries(available, [], loadedPluginsRef.current, pluginModuleUrlByIdRef.current);
    const matchingIds = (entries: readonly PluginRegistryEntry[]) => entries.filter(entry => entry.tags?.includes(tag)).map(entry => entry.pluginId);
    const groupProtected = (): Set<string> => {
      const loaded = loadedPluginsRef.current;
      const protectedIds = new Set([primaryPluginId].filter((id): id is string => !!id));
      for (const owner of captureProgramRetirementOwnersV1(loaded, sessionRef.current)) protectedIds.add(owner.session.pluginId);
      for (const entry of core.openDocumentSessionsRef.current.values()) protectedIds.add(entry.plugin.pluginId);
      for (const entry of contributorInstancesRef.current.values()) protectedIds.add(entry.pluginId);
      if (directoryHomeOwnerRef.current) protectedIds.add(directoryHomeOwnerRef.current.plugin.pluginId);
      for (const entry of loaded) if (pluginHandleHasActiveWorkV1(entry.handle)) protectedIds.add(entry.handle.pluginId);
      return protectedIds;
    };
    setGroupResult(null);
    try {
      const available = availableEntries();
      const entries = groupEntries(available);
      selected = matchingIds(entries);
      const selectedSources = new Map(available.map(entry => [entry.pluginId, entry]));
      setGroupProgress({ tag, completed: 0, total: selected.length });
      const active = new Set(loadedPluginsRef.current.map(entry => entry.handle.pluginId));
      const selectedIds = new Set(selected);
      const isSelectionCurrent: PluginSelectionCurrentV1 = (candidateIds = [], acquiredSources) => {
        if (groupAuthorityRef.current !== authority) return false;
        const latest = availableEntries();
        const matching = matchingIds(groupEntries(latest));
        const latestSources = new Map(latest.map(entry => [entry.pluginId, entry]));
        const moduleCurrent = (id: string): boolean => {
          if (withdrawn.has(id)) return false;
          const expected = selectedSources.get(id);
          const current = latestSources.get(id);
          const acquired = acquiredSources?.get(id);
          const announcedBuilds = builds.get(id);
          if (acquired?.sourceRebuiltAt !== undefined && announcedBuilds) {
            for (const [url, stamp] of announcedBuilds) {
              if (stamp > (acquired.sourceRebuiltAt ?? -1) && (url === undefined || sameGroupSourceUrlV1(url, acquired.moduleUrl))) return false;
            }
          }
          const announced = pendingGroupModuleUrlsRef.current.get(id);
          if (announced === null || (announced !== undefined && (acquired !== undefined || action === "unload") && !sameGroupSourceUrlV1(announced, acquired?.moduleUrl ?? expected?.moduleUrl))) return false;
          const listingUnchanged = expected?.moduleUrl === current?.moduleUrl;
          if (selectedIds.has(id)) {
            if (acquired && !acquired.tags.includes(tag)) return false;
            if (current?.tags !== undefined && !current.tags.includes(tag) && (!listingUnchanged || expected?.tags?.includes(tag))) return false;
          }
          return listingUnchanged || (acquired ? sameGroupSourceUrlV1(current?.moduleUrl, acquired.moduleUrl) : action !== "unload" && current !== undefined);
        };
        return matching.length === selectedIds.size && matching.every(id => selectedIds.has(id) && moduleCurrent(id))
          && candidateIds.every(moduleCurrent) && [...(acquiredSources?.keys() ?? [])].every(moduleCurrent);
      };
      const intent = { selectedPluginIds: selectedIds, isSelectionCurrent };
      const retirement = action === "unload" ? planPluginGroupUnload(entries, selected, active, groupProtected()) : null;
      const preblocked = action === "reload" ? planPluginGroupReloadBlocked(entries, selected, active, groupProtected()) : retirement?.blocked ?? [];
      const admission = action === "unload" ? null : planPluginGroupLoad(entries, selected.filter(id => !preblocked.includes(id)), active, action === "reload", pluginSuppressionFor(suppressedPluginIdsRef.current, intent));
      const dormant = retirement ? selected.filter(id => !active.has(id) && !retirement.blocked.includes(id)) : [];
      const ids = retirement ? [...retirement.unload, ...dormant] : admission!.load;
      let prerequisites: ReadonlyMap<string, readonly string[]> | undefined = admission?.prerequisites;
      if (retirement) {
        for (const id of ids) {
          signal.throwIfAborted();
          pendingGroupEntriesRef.current.add(id);
          suppress(id);
          pluginInstallAbortsRef.current.get(id)?.abort();
        }
        const retiring = new Map(ids.map(id => [id, [] as string[]]));
        const byId = new Map(entries.map(entry => [entry.pluginId, entry]));
        const pending = [...retirement.unload], reached = new Set(pending);
        for (const id of pending) {
          const entry = byId.get(id);
          if (!entry) continue;
          for (const { pluginId } of requiredDependencies(entry)) {
            if (retiring.has(id)) retiring.get(pluginId)?.push(id);
            if (reached.has(pluginId)) continue;
            reached.add(pluginId);
            pending.push(pluginId);
          }
        }
        prerequisites = retiring;
      }
      const skipped = admission?.blocked.length ?? 0;
      const report = (completed: number, total: number) => {
        if (groupAuthorityRef.current === authority) setGroupProgress({ tag, completed, total: total + skipped });
      };
      report(0, ids.length);
      const catalogSingle = ids.length === 1 && loadedPluginsRef.current.some(entry => entry.handle.pluginId === ids[0] && entry.catalogModule !== undefined);
      const groupCanRetire = (id: string, acquiredSources?: ReadonlyMap<string, AcquiredPluginSourceV1>): boolean => {
        try {
          if (groupAuthorityRef.current !== authority || action === "reload" && !isSelectionCurrent(undefined, acquiredSources)) return false;
          const entriesNow = groupEntries(), selectedNow = matchingIds(entriesNow);
          const currentActive = new Set(loadedPluginsRef.current.map(entry => entry.handle.pluginId));
          if (!selectedNow.includes(id)) return false;
          const protectedNow = groupProtected();
          if (action === "reload") return !planPluginGroupReloadBlocked(entriesNow, selectedNow, currentActive, protectedNow).includes(id);
          if (!currentActive.has(id)) for (const owner of currentActive) protectedNow.add(owner);
          return !planPluginGroupUnload(entriesNow, selectedNow, currentActive, protectedNow).blocked.includes(id);
        } catch { return false; }
      };
      const settled = action === "reload" && !catalogSingle && ids.some(id => active.has(id)) ? await reloadPluginGroup(ids, signal, report, selectedIds, isSelectionCurrent) : await runGroupSteps(ids, async (id, stepSignal) => {
        if (action === "unload") {
          stepSignal.throwIfAborted();
          if (pluginOpInFlightRef.current.has(id)) return "in-flight";
          if (!groupCanRetire(id)) return "refused";
          if (!loadedPluginsRef.current.some(entry => entry.handle.pluginId === id)) {
            provisionalSuppression.delete(id);
            return "loaded";
          }
          const entriesNow = groupEntries();
          const admitted = entriesNow.find(entry => entry.pluginId === id);
          suppress(id);
          let retired = false, failure = false;
          try {
            await uninstallPlugin(id, stepSignal, "group", () => groupCanRetire(id));
          } catch {
            failure = true;
          } finally {
            retired = !loadedPluginsRef.current.some(entry => entry.handle.pluginId === id);
            if (retired) {
              provisionalSuppression.delete(id);
              if (admitted) retiredEntries.push(admitted);
            }
          }
          return retired ? (failure ? "failed-after-commit" : "loaded") : (failure ? "failed" : "refused");
        }
        if (!isSelectionCurrent([id])) return "refused";
        return action === "reload" && selectedIds.has(id)
          ? reloadPlugin(id, undefined, stepSignal, { ...intent, isSelectionCurrent: (candidateIds, acquiredSources) => isSelectionCurrent(candidateIds, acquiredSources) && (!loadedPluginsRef.current.some(entry => entry.handle.pluginId === id) || groupCanRetire(id, acquiredSources)) })
          : installPlugin(id, undefined, stepSignal, intent);
      }, (id, waitSignal) => pluginOpInFlightRef.current.waitForRelease(id, waitSignal), signal, report, prerequisites);
      const result = { ...settled, total: settled.total + skipped, outcome: settled.outcome === "complete" && skipped > 0 ? "refused" as const : settled.outcome };
      const blocked = [...new Set([...preblocked, ...(admission?.blocked ?? []), ...(result.blocked ?? [])])].sort();
      if (groupAuthorityRef.current === authority) setGroupResult({ tag, ...result, blocked });
      return result;
    } catch {
      if (groupAuthorityRef.current === authority) setGroupResult({ tag, completed: 0, total: selected.length, outcome: signal.aborted ? "cancelled" : "failed", blocked: [] });
    } finally {
      for (const id of provisionalSuppression) releaseSuppression(id);
      const discoverable = retiredEntries.filter(entry => pendingGroupEntriesRef.current.has(entry.pluginId));
      pendingGroupEntriesRef.current.clear();
      groupOperationRef.current = null;
      setGroupProgress(null);
      if (discoverable.length && groupAuthorityRef.current === authority) {
        for (const entry of discoverable) pendingRetiredGroupEntriesRef.current.set(entry.pluginId, entry);
        void refreshPluginGroups();
      }
    }
  }, [installPlugin, reloadPlugin, reloadPluginGroup, uninstallPlugin, primaryPluginId, pluginSource, refreshPluginGroups]);
  const cancelPluginGroup = useCallback(() => groupOperationRef.current?.controller.abort(), []);
  return {
    primaryPluginId, shellPluginCanvasStatus, hubPluginSource, extensionRegistry, pluginSource, pluginModuleUrlByIdRef,
    establishPrimaryWithShardRetry, installPlugin, installingPluginIds, pluginInstallProgress, cancelPluginInstalls,
    commandStalls, commandStallClockMs, installHubDocumentProgram, reloadPlugin, uninstallPlugin, extensionLedger,
    extensionLedgerRef, extensionIdSet, installExtension, installExtensionFromFile, uninstallExtension,
    setExtensionEnabled, activateOnDemand, cancelOnDemand, suppressedPluginIdsRef, retainedGroupEntries, discoveredGroupEntries, refreshPluginGroups, cancelPluginGroupRefresh, groupRefreshState, changePluginGroup, cancelPluginGroup, groupProgress, groupResult
  };
}
