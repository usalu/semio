/** 🚀️ Primary session establishment, plugin install, reload and uninstall, hub program installs and the extension ledger with its install, uninstall and enable operations.
 *
 * 🧱️ Child hook module of {@link ../🟦️.tsx | ShellHost}: `usePluginLifecycle` runs the original statements in order and returns the bindings later hooks and the render read; the parent merges them into the shared core object.
 */

// #region 🔌️Adapters
import type { ShellCoreAfterDirectoryAndRoute } from "../🛂️directory-route/🟦️.ts";
import { usePluginInstallCallbacks, usePluginLifecycleState } from "./🧱️lifecycle-state-and-install/🟦️.ts";
import { useOnDemandActivation } from "./⏳️on-demand-activation/🟦️.ts";
import { useExtensionCallbacks, usePluginReloadCallbacks } from "./🔄️reload-and-extension-callbacks/🟦️.ts";
import { useCallback, useEffect, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { catalogPluginRegistryEntries } from "@semio-tech/framework";
import { planPluginGroupLoad, planPluginGroupUnload } from "./group-plan.ts";
import { runGroupSteps } from "./group-steps.ts";
import { availableGroupEntries, listGroupEntries, mergeDiscoveredGroupEntries, pluginGroupEntries } from "./group-entries.ts";
// #endregion 🔌️Adapters

export type ShellCoreAfterPluginLifecycle = ShellCoreAfterDirectoryAndRoute & ReturnType<typeof usePluginLifecycle>;
export function usePluginLifecycle(core: ShellCoreAfterDirectoryAndRoute) {
  const suppressedPluginIdsRef = useRef(new Set<string>());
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
  useEffect(() => {
    if (groupSourceRef.current !== pluginSource) {
      groupAbortRef.current?.abort();
      groupRefreshAbortRef.current?.abort();
      discoveredGroupEntriesRef.current = [];
      setDiscoveredGroupEntries([]);
      setGroupRefreshState(null);
      pendingGroupEntriesRef.current.clear();
      retainedGroupEntriesRef.current = [];
      setRetainedGroupEntries([]);
      setGroupResult(null);
      groupSourceRef.current = pluginSource;
    }
    const unsubscribe = pluginSource.subscribe(event => {
      if (event.kind !== "removed") return;
      if (groupActionRef.current !== "unload") groupAbortRef.current?.abort();
      groupRefreshAbortRef.current?.abort();
      setGroupRefreshState(state => state === "complete" ? null : state);
      const discovered = discoveredGroupEntriesRef.current.filter(entry => entry.pluginId !== event.pluginId);
      if (discovered.length !== discoveredGroupEntriesRef.current.length) { discoveredGroupEntriesRef.current = discovered; setDiscoveredGroupEntries(discovered); }
      pendingGroupEntriesRef.current.delete(event.pluginId);
      const entries = retainedGroupEntriesRef.current.filter(entry => entry.pluginId !== event.pluginId);
      if (entries.length === retainedGroupEntriesRef.current.length) return;
      retainedGroupEntriesRef.current = entries;
      setRetainedGroupEntries(entries);
    });
    return () => { const pending = groupRefreshAbortRef.current; groupRefreshAbortRef.current = null; pending?.abort(); unsubscribe(); };
  }, [pluginSource]);
  const refreshPluginGroups = useCallback(async () => {
    groupRefreshAbortRef.current?.abort();
    const abort = new AbortController();
    groupRefreshAbortRef.current = abort;
    setGroupRefreshState("loading");
    try {
      const entries = await listGroupEntries(() => pluginSource.list(abort.signal), abort.signal);
      if (groupRefreshAbortRef.current !== abort || groupSourceRef.current !== pluginSource) return;
      const availableIds = new Set(entries.map(entry => entry.pluginId));
      const residentIds = new Set(loadedPluginsRef.current.filter(entry => !entry.catalogModule).map(entry => entry.handle.pluginId));
      const retained = retainedGroupEntriesRef.current.filter(entry => availableIds.has(entry.pluginId) || residentIds.has(entry.pluginId));
      retainedGroupEntriesRef.current = retained;
      setRetainedGroupEntries(retained);
      discoveredGroupEntriesRef.current = [...entries];
      setDiscoveredGroupEntries([...entries]);
      setGroupRefreshState("complete");
    } catch {
      if (groupRefreshAbortRef.current === abort && groupSourceRef.current === pluginSource) setGroupRefreshState(abort.signal.aborted ? "cancelled" : "failed");
    } finally { if (groupRefreshAbortRef.current === abort) groupRefreshAbortRef.current = null; }
  }, [pluginSource]);
  const cancelPluginGroupRefresh = useCallback(() => groupRefreshAbortRef.current?.abort(), []);
  const { installPlugin, installingPluginIds, pluginInstallProgress, cancelPluginInstalls, commandStalls, commandStallClockMs, installHubDocumentProgram } = usePluginInstallCallbacks({ pluginOpInFlightRef, loadedPluginsRef, hubPluginSource, registry, pluginSource, dispatch, pluginInstallAbortsRef, notePluginInstallProgress, pluginModuleUrlByIdRef, recordPluginArtifactRebuiltAt, primaryPluginId, sessionRef, establishPrimaryWithShardRetry, appId, pluginStatusById, pluginInstallProgressById, extensionRegistry, suppressedPluginIdsRef });
  const { extensionTargetById, commitExtensionLedger, dispatchSpaceExtensionOp, reloadPlugin, reloadPluginGroup, uninstallPlugin, extensionLedger, extensionLedgerRef, extensionIdSet } = usePluginReloadCallbacks({ pluginOpInFlightRef, loadedPluginsRef, installPlugin, dispatch, pluginSource, sessionRef, directoryHomeOwnerRef, backboneWorkerRef, retireDirectoryHomeOwner, core, contributorInstancesRef, hostMode, suppressedPluginIdsRef, pluginModuleUrlByIdRef, recordPluginArtifactRebuiltAt, establishPrimarySession, primaryPluginId, pluginArtifactRebuiltAtRef, catalog, uiLocaleRef, uiTerminologyRef, extraWindowInstancesRef });
  const installRequestedPlugin = useCallback((pluginId: string, rebuiltAt?: number, signal?: AbortSignal) => {
    return installPlugin(pluginId, rebuiltAt, signal, { allowSuppressed: true });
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
    const provisionalSuppression = new Set<string>();
    const suppress = (id: string) => {
      if (suppressedPluginIdsRef.current.has(id)) return;
      suppressedPluginIdsRef.current.add(id);
      provisionalSuppression.add(id);
    };
    const releaseSuppression = (id: string) => {
      if (provisionalSuppression.delete(id)) suppressedPluginIdsRef.current.delete(id);
    };
    setGroupResult(null);
    try {
      const entries = pluginGroupEntries(catalogPluginRegistryEntries(catalog), mergeDiscoveredGroupEntries(retainedGroupEntriesRef.current, discoveredGroupEntriesRef.current), loadedPluginsRef.current, pluginModuleUrlByIdRef.current);
      selected = entries.filter(entry => entry.tags?.includes(tag)).map(entry => entry.pluginId);
      setGroupProgress({ tag, completed: 0, total: selected.length });
      const protectedIds = new Set([primaryPluginId, sessionRef.current?.pluginId].filter((id): id is string => !!id));
      if (action === "unload") for (const id of selected) if (!protectedIds.has(id)) {
        signal.throwIfAborted();
        suppress(id);
        pluginInstallAbortsRef.current.get(id)?.abort();
        await pluginOpInFlightRef.current.waitForRelease(id, signal);
      }
      const active = new Set(loadedPluginsRef.current.map(entry => entry.handle.pluginId));
      const selectedIds = new Set(selected);
      const retirement = action === "unload" ? planPluginGroupUnload(entries, selected, active, protectedIds) : null;
      const ids = retirement?.unload ?? planPluginGroupLoad(entries, selected, active, action === "reload");
      const preblocked = retirement?.blocked ?? [];
      setGroupProgress({ tag, completed: 0, total: ids.length });
      if (action === "unload") for (const id of preblocked) releaseSuppression(id);
      if (retirement) for (const id of ids) pendingGroupEntriesRef.current.add(id);
      const available = retirement && ids.length ? await availableGroupEntries(() => pluginSource.list(signal), signal) : undefined;
      const result = action === "reload" && ids.length > 1 && ids.some(id => active.has(id)) ? await reloadPluginGroup(ids, signal, (completed, total) => setGroupProgress({ tag, completed, total })) : await runGroupSteps(ids, async (id, stepSignal) => {
        if (action === "unload") {
          stepSignal.throwIfAborted();
          const entriesNow = pluginGroupEntries(catalogPluginRegistryEntries(catalog), mergeDiscoveredGroupEntries(retainedGroupEntriesRef.current, discoveredGroupEntriesRef.current), loadedPluginsRef.current, pluginModuleUrlByIdRef.current);
          const currentActive = new Set(loadedPluginsRef.current.map(entry => entry.handle.pluginId));
          const currentProtected = new Set([primaryPluginId, sessionRef.current?.pluginId].filter((value): value is string => !!value));
          const selectedNow = entriesNow.filter(entry => entry.tags?.includes(tag)).map(entry => entry.pluginId);
          if (!selectedNow.includes(id) || !planPluginGroupUnload(entriesNow, selectedNow, currentActive, currentProtected).unload.includes(id)) return "refused";
          if (pluginOpInFlightRef.current.has(id)) return "in-flight";
          const admitted = entriesNow.find(entry => entry.pluginId === id);
          suppress(id);
          let retired = false;
          try {
            await uninstallPlugin(id);
          } finally {
            retired = !loadedPluginsRef.current.some(entry => entry.handle.pluginId === id);
            if (retired) {
              provisionalSuppression.delete(id);
              const remaining = retainedGroupEntriesRef.current.filter(entry => entry.pluginId !== id);
              const sourceEntry = available?.get(id);
              if (sourceEntry && admitted && pendingGroupEntriesRef.current.has(id)) {
                const retained = [...remaining, { ...admitted, moduleUrl: sourceEntry.moduleUrl }];
                retainedGroupEntriesRef.current = retained;
                setRetainedGroupEntries(retained);
              } else if (remaining.length !== retainedGroupEntriesRef.current.length) {
                retainedGroupEntriesRef.current = remaining;
                setRetainedGroupEntries(remaining);
              }
            }
          }
          return retired ? "loaded" : "refused";
        }
        return action === "reload" && selectedIds.has(id) ? reloadPlugin(id, undefined, stepSignal, { allowSuppressed: true }) : installPlugin(id, undefined, stepSignal, { allowSuppressed: true });
      }, (id, waitSignal) => pluginOpInFlightRef.current.waitForRelease(id, waitSignal), signal, (completed, total) => setGroupProgress({ tag, completed, total }));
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
      pendingGroupEntriesRef.current.clear();
      groupAbortRef.current = null;
      groupActionRef.current = null;
      setGroupProgress(null);
    }
  }, [catalog, installPlugin, reloadPlugin, reloadPluginGroup, uninstallPlugin, primaryPluginId, pluginSource]);
  const cancelPluginGroup = useCallback(() => groupAbortRef.current?.abort(), []);
  return {
    primaryPluginId, shellPluginCanvasStatus, hubPluginSource, extensionRegistry, pluginSource,
    establishPrimaryWithShardRetry, installPlugin, installingPluginIds, pluginInstallProgress, cancelPluginInstalls,
    commandStalls, commandStallClockMs, installHubDocumentProgram, reloadPlugin, uninstallPlugin, extensionLedger,
    extensionLedgerRef, extensionIdSet, installExtension, installExtensionFromFile, uninstallExtension,
    setExtensionEnabled, activateOnDemand, cancelOnDemand, suppressedPluginIdsRef, retainedGroupEntries, discoveredGroupEntries, refreshPluginGroups, cancelPluginGroupRefresh, groupRefreshState, changePluginGroup, cancelPluginGroup, groupProgress, groupResult
  };
}
