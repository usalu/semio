/** 🚀️ Primary session establishment, plugin install, reload and uninstall, hub program installs and the extension ledger with its install, uninstall and enable operations.
 *
 * 🧱️ Child hook module of {@link ../🟦️.tsx | ShellHost}: `usePluginLifecycle` runs the original statements in order and returns the bindings later hooks and the render read; the parent merges them into the shared core object.
 */

// #region 🔌️Adapters
import type { ShellCoreAfterDirectoryAndRoute } from "../🛂️directory-route/🟦️.ts";
import { usePluginInstallCallbacks, usePluginLifecycleState } from "./🧱️lifecycle-state-and-install/🟦️.ts";
import { useOnDemandActivation } from "./⏳️on-demand-activation/🟦️.ts";
import { useExtensionCallbacks, usePluginReloadCallbacks } from "./🔄️reload-and-extension-callbacks/🟦️.ts";
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { catalogPluginRegistryEntries, type PluginRegistryEntry } from "@semio-tech/framework";
import { planPluginGroupReloadBlocked, planPluginGroupUnload } from "./group-plan.ts";
import { planPluginGroupAction } from "./group-action.ts";
import { captureProgramRetirementOwnersV1 } from "../🚪️program-retirement/🟦️.ts";
import { pluginHandleHasActiveWorkV1 } from "../../🔌️PluginRuntime/🧩️module-loader/activity.ts";
import { runGroupSteps } from "./group-steps.ts";
import { listGroupEntries, mergeDiscoveredGroupEntries, pluginGroupEntries, sameGroupSourceUrlV1 } from "./group-entries.ts";
import type { LoadedProgramState } from "../../🐚️Shell/📦️program-sessions/🟦️.ts";
// #endregion 🔌️Adapters

export type ShellCoreAfterPluginLifecycle = ShellCoreAfterDirectoryAndRoute & ReturnType<typeof usePluginLifecycle>;
export function usePluginLifecycle(core: ShellCoreAfterDirectoryAndRoute) {
  const suppressedPluginIdsRef = useRef(new Set<string>());
  const provisionalGroupSuppressionRef = useRef(new Set<string>());
  const pendingManualGroupEntriesRef = useRef(new Map<string, PluginRegistryEntry>());
  const groupAbortRef = useRef<AbortController | null>(null);
  const groupActionRef = useRef<"load" | "unload" | "reload" | null>(null);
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
  const groupSourceRef = useRef(pluginSource);
  const groupAuthorityRef = useRef({ catalog, pluginSource });
  useLayoutEffect(() => { groupAuthorityRef.current = { catalog, pluginSource }; }, [catalog, pluginSource]);
  const refreshPluginGroupDiscovery = useCallback(async (retired: readonly PluginRegistryEntry[]) => {
    groupRefreshAbortRef.current?.abort();
    const abort = new AbortController();
    groupRefreshAbortRef.current = abort;
    setGroupRefreshState("loading");
    try {
      const entries = await listGroupEntries(() => pluginSource.list(abort.signal), abort.signal);
      if (groupRefreshAbortRef.current !== abort || groupAuthorityRef.current.pluginSource !== pluginSource) return;
      const available = new Map(entries.map(entry => [entry.pluginId, entry]));
      const residentIds = new Set(loadedPluginsRef.current.filter(entry => !entry.catalogModule).map(entry => entry.handle.pluginId));
      const retainedById = new Map(retainedGroupEntriesRef.current.filter(entry => sameGroupSourceUrlV1(available.get(entry.pluginId)?.moduleUrl, entry.moduleUrl) || residentIds.has(entry.pluginId)).map(entry => [entry.pluginId, entry]));
      const pendingManual = [...pendingManualGroupEntriesRef.current.values()];
      pendingManualGroupEntriesRef.current.clear();
      for (const admitted of [...retired, ...pendingManual]) {
        const source = available.get(admitted.pluginId);
        if (sameGroupSourceUrlV1(source?.moduleUrl, admitted.moduleUrl) && !residentIds.has(admitted.pluginId)) retainedById.set(admitted.pluginId, admitted);
      }
      const retained = [...retainedById.values()];
      retainedGroupEntriesRef.current = retained;
      setRetainedGroupEntries(retained);
      discoveredGroupEntriesRef.current = [...entries];
      setDiscoveredGroupEntries([...entries]);
      setGroupRefreshState("complete");
    } catch {
      if (groupRefreshAbortRef.current === abort && groupAuthorityRef.current.pluginSource === pluginSource) setGroupRefreshState(abort.signal.aborted ? "cancelled" : "failed");
    } finally { if (groupRefreshAbortRef.current === abort) groupRefreshAbortRef.current = null; }
  }, [pluginSource]);
  const refreshPluginGroups = useCallback(() => refreshPluginGroupDiscovery([]), [refreshPluginGroupDiscovery]);
  useEffect(() => {
    if (groupSourceRef.current !== pluginSource) {
      discoveredGroupEntriesRef.current = [];
      setDiscoveredGroupEntries([]);
      setGroupRefreshState(null);
      pendingGroupEntriesRef.current.clear();
      pendingManualGroupEntriesRef.current.clear();
      retainedGroupEntriesRef.current = [];
      setRetainedGroupEntries([]);
      setGroupResult(null);
      groupSourceRef.current = pluginSource;
    }
    let subscribed = true;
    let refreshQueued = false;
    const unsubscribe = pluginSource.subscribe(event => {
      if (!subscribed) return;
      groupRefreshAbortRef.current?.abort();
      if (event.kind === "removed") {
        if (groupActionRef.current !== "unload") groupAbortRef.current?.abort();
        const discovered = discoveredGroupEntriesRef.current.filter(entry => entry.pluginId !== event.pluginId);
        if (discovered.length !== discoveredGroupEntriesRef.current.length) { discoveredGroupEntriesRef.current = discovered; setDiscoveredGroupEntries(discovered); }
        pendingGroupEntriesRef.current.delete(event.pluginId);
        pendingManualGroupEntriesRef.current.delete(event.pluginId);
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
      groupAbortRef.current?.abort();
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
    pendingManualGroupEntriesRef.current.set(id, admitted);
    void refreshPluginGroupDiscovery([]);
  }, [pluginModuleUrlByIdRef, pluginSource, refreshPluginGroupDiscovery]);
  const cancelPluginGroupRefresh = useCallback(() => groupRefreshAbortRef.current?.abort(), []);
  const { installPlugin, installingPluginIds, pluginInstallProgress, cancelPluginInstalls, commandStalls, commandStallClockMs, installHubDocumentProgram } = usePluginInstallCallbacks({ pluginOpInFlightRef, loadedPluginsRef, hubPluginSource, registry, pluginSource, dispatch, pluginInstallAbortsRef, notePluginInstallProgress, pluginModuleUrlByIdRef, recordPluginArtifactRebuiltAt, primaryPluginId, sessionRef, establishPrimaryWithShardRetry, appId, pluginStatusById, pluginInstallProgressById, extensionRegistry, suppressedPluginIdsRef });
  const { extensionTargetById, commitExtensionLedger, dispatchSpaceExtensionOp, reloadPlugin, reloadPluginGroup, uninstallPlugin, extensionLedger, extensionLedgerRef, extensionIdSet } = usePluginReloadCallbacks({ pluginOpInFlightRef, loadedPluginsRef, installPlugin, dispatch, pluginSource, sessionRef, directoryHomeOwnerRef, backboneWorkerRef, retireDirectoryHomeOwner, core, contributorInstancesRef, hostMode, suppressedPluginIdsRef, onManualPluginUnloaded, pluginModuleUrlByIdRef, recordPluginArtifactRebuiltAt, establishPrimarySession, primaryPluginId, pluginArtifactRebuiltAtRef, catalog, uiLocaleRef, uiTerminologyRef, extraWindowInstancesRef });
  const installRequestedPlugin = useCallback((pluginId: string, rebuiltAt?: number, signal?: AbortSignal) => {
    return installPlugin(pluginId, rebuiltAt, signal, { selectedPluginIds: new Set([pluginId]) });
  }, [installPlugin]);
  const { activateOnDemand, cancelOnDemand } = useOnDemandActivation({ core, installPlugin: installRequestedPlugin, suppressedPluginIdsRef });
  const { installExtension, installExtensionFromFile, uninstallExtension, setExtensionEnabled } = useExtensionCallbacks({ extensionStoreUrl, extensionFetchAbortRef, pluginOpInFlightRef, extensionTargetById, commitExtensionLedger, dispatchSpaceExtensionOp, extensionRoute, loadedPluginsRef, installPlugin, uninstallPlugin, showTransientNoticeRef: core.showTransientNoticeRef, uiLocaleRef });
  const changePluginGroup = useCallback(async (tag: string, action: "load" | "unload" | "reload") => {
    if (groupAbortRef.current) return;
    const abort = new AbortController();
    groupAbortRef.current = abort;
    groupActionRef.current = action;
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
      const selectedModules = new Map(available.map(entry => [entry.pluginId, entry.moduleUrl]));
      setGroupProgress({ tag, completed: 0, total: selected.length });
      const protectedIds = action === "unload" ? groupProtected() : new Set<string>();
      if (action === "unload") {
        for (const id of selected) if (!protectedIds.has(id)) pendingGroupEntriesRef.current.add(id);
        for (const id of selected) if (!protectedIds.has(id)) {
          signal.throwIfAborted();
          suppress(id);
          pluginInstallAbortsRef.current.get(id)?.abort();
          await pluginOpInFlightRef.current.waitForRelease(id, signal);
        }
      }
      const active = new Set(loadedPluginsRef.current.map(entry => entry.handle.pluginId));
      const selectedIds = new Set(selected);
      const isSelectionCurrent = (): boolean => {
        if (groupAuthorityRef.current.pluginSource !== pluginSource) return false;
        const latest = availableEntries();
        const matching = matchingIds(groupEntries(latest));
        const latestModules = new Map(latest.map(entry => [entry.pluginId, entry.moduleUrl]));
        return matching.length === selectedIds.size && matching.every(id => selectedIds.has(id) && selectedModules.get(id) === latestModules.get(id));
      };
      const intent = { selectedPluginIds: selectedIds, isSelectionCurrent };
      const { ids, blocked: preblocked, prerequisites } = planPluginGroupAction(
        action, entries, selected, active, action === "load" ? protectedIds : groupProtected(), suppressedPluginIdsRef.current,
      );
      setGroupProgress({ tag, completed: 0, total: ids.length });
      if (action === "unload") for (const id of preblocked) releaseSuppression(id);
      const catalogSingle = ids.length === 1 && loadedPluginsRef.current.some(entry => entry.handle.pluginId === ids[0] && entry.catalogModule !== undefined);
      const replacing = ids.filter(id => active.has(id));
      const groupCanRetire = (targets: readonly string[]): boolean => {
        try {
          if (groupAuthorityRef.current.pluginSource !== pluginSource || action === "reload" && !isSelectionCurrent()) return false;
          const entriesNow = groupEntries(), selectedNow = matchingIds(entriesNow);
          const currentActive = new Set(loadedPluginsRef.current.map(entry => entry.handle.pluginId));
          if (action === "reload") {
            const blocked = new Set(planPluginGroupReloadBlocked(entriesNow, selectedNow, currentActive, groupProtected()));
            return targets.every(id => selectedIds.has(id) && !blocked.has(id));
          }
          const allowed = new Set(planPluginGroupUnload(entriesNow, selectedNow, currentActive, groupProtected()).unload);
          return targets.every(id => allowed.has(id));
        } catch { return false; }
      };
      const result = action === "reload" && !catalogSingle && replacing.length > 0 ? await reloadPluginGroup(ids, signal, (completed, total) => setGroupProgress({ tag, completed, total }), selectedIds, () => groupCanRetire(replacing)) : await runGroupSteps(ids, async (id, stepSignal) => {
        if (action === "unload") {
          stepSignal.throwIfAborted();
          if (!groupCanRetire([id])) return "refused";
          const entriesNow = groupEntries();
          if (pluginOpInFlightRef.current.has(id)) return "in-flight";
          const admitted = entriesNow.find(entry => entry.pluginId === id);
          suppress(id);
          let retired = false, failure = false;
          try {
            await uninstallPlugin(id, stepSignal, "group", () => groupCanRetire([id]));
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
        if (!isSelectionCurrent()) return "refused";
        return action === "reload" && selectedIds.has(id) ? reloadPlugin(id, undefined, stepSignal, { ...intent, isSelectionCurrent: () => isSelectionCurrent() && (!loadedPluginsRef.current.some(entry => entry.handle.pluginId === id) || groupCanRetire([id])) }) : installPlugin(id, undefined, stepSignal, intent);
      }, (id, waitSignal) => pluginOpInFlightRef.current.waitForRelease(id, waitSignal), signal, (completed, total) => setGroupProgress({ tag, completed, total }), prerequisites);
      if (action === "unload" && result.outcome === "complete") {
        const stillLoaded = new Set(loadedPluginsRef.current.map(entry => entry.handle.pluginId));
        for (const id of provisionalSuppression) if (!stillLoaded.has(id)) provisionalSuppression.delete(id);
      }
      const batchBlocked: readonly string[] = "blocked" in result && Array.isArray(result.blocked) ? result.blocked : [];
      const blocked = [...new Set([...preblocked, ...batchBlocked])].sort();
      if (groupSourceRef.current === pluginSource) setGroupResult({ tag, ...result, blocked });
      return result;
    } catch {
      if (groupSourceRef.current === pluginSource) setGroupResult({ tag, completed: 0, total: selected.length, outcome: signal.aborted ? "cancelled" : "failed", blocked: [] });
    } finally {
      for (const id of provisionalSuppression) releaseSuppression(id);
      const discoverable = retiredEntries.filter(entry => pendingGroupEntriesRef.current.has(entry.pluginId));
      pendingGroupEntriesRef.current.clear();
      groupAbortRef.current = null;
      groupActionRef.current = null;
      setGroupProgress(null);
      if (discoverable.length && !signal.aborted && groupSourceRef.current === pluginSource && !groupRefreshAbortRef.current) {
        void refreshPluginGroupDiscovery(discoverable);
      }
    }
  }, [installPlugin, reloadPlugin, reloadPluginGroup, uninstallPlugin, primaryPluginId, pluginSource, refreshPluginGroupDiscovery]);
  const cancelPluginGroup = useCallback(() => groupAbortRef.current?.abort(), []);
  return {
    primaryPluginId, shellPluginCanvasStatus, hubPluginSource, extensionRegistry, pluginSource, pluginModuleUrlByIdRef,
    establishPrimaryWithShardRetry, installPlugin, installingPluginIds, pluginInstallProgress, cancelPluginInstalls,
    commandStalls, commandStallClockMs, installHubDocumentProgram, reloadPlugin, uninstallPlugin, extensionLedger,
    extensionLedgerRef, extensionIdSet, installExtension, installExtensionFromFile, uninstallExtension,
    setExtensionEnabled, activateOnDemand, cancelOnDemand, suppressedPluginIdsRef, retainedGroupEntries, discoveredGroupEntries, refreshPluginGroups, cancelPluginGroupRefresh, groupRefreshState, changePluginGroup, cancelPluginGroup, groupProgress, groupResult
  };
}
