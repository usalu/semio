/** 🔄️ The plugin reload, space extension operation and extension install, uninstall and enable callbacks. */
import { admitsPluginCandidate, admitsPluginCandidates, hasRequiredPluginDependent, localPluginDependencyNodes, pluginPrerequisiteReserved, reservePluginPrerequisites, withPluginDependency, pluginSuppressionFor, acquiredPluginSourcesV1, type PluginSelectionIntent, type PluginSelectionCurrentV1 } from "../candidate-dependencies.ts";
import { captureProgramRetirementOwnersV1, sameProgramRetirementOwnersV1, type ProgramRetirementLeaseV1 } from "../../🚪️program-retirement/🟦️.ts";
import { capturePreparedPluginModuleBatchV1, pluginHandleHasActiveWorkV1 } from "../../../🔌️PluginRuntime/🧩️module-loader/🟦️.ts";
import { planPluginGroupReloadBlocked, planPluginGroupReplacement } from "../group-plan.ts";
import { useCallback, useMemo, useRef, useState } from "../../../⚛️react-port/🟦️.ts";
import { requiredDependencies, type ProgramHotSwapEvent, retireContributorInstances, panelViewContext } from "@semio-tech/framework";
import { type PluginInstallOutcome } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { captureStagedPluginReplacementBatchV1, stagePluginReplacementV1, type StagedPluginReplacementV1 } from "./staged-replacement.ts";
import { buildActiveUtilityByWindowId, sessionWindowInstances } from "../../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { panelJsonFromState, parsePanelState } from "../../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import { type PluginWasmHandle } from "../../../🔌️PluginRuntime/🟦️.tsx";
import type { LoadedProgramState } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { encodeWindowActionInvocation } from "../../📨️window-invocation/🟦️.ts";
import { reloadRetainsActiveApp } from "../../🔐️identity-binding/🟦️.ts";
import type { ShellCoreAfterDirectoryAndRoute } from "../../🛂️directory-route/🟦️.ts";
import type { usePluginInstallCallbacks, usePluginLifecycleState } from "../🧱️lifecycle-state-and-install/🟦️.ts";
import { applyExtensionLedgerEventV1, commitExtensionLedgerEventV1, extensionInstallRefusalTextV1, readExtensionLedgerV1, type ExtensionLedgerEventV1 } from "../../../🛠️ShellHelpers/🧩️extension-lifecycle/🟦️.ts";

/** 🔄️ A reload shares install outcomes and also reports retirement refusal or cancellation. */
export type PluginReloadOutcome = PluginInstallOutcome | "refused" | "cancelled";

/** 🔁 Builds the reload plugin callback and the space extension operation dispatcher. */
export function usePluginReloadCallbacks({ pluginOpInFlightRef, loadedPluginsRef, installPlugin, dispatch, pluginSource, sessionRef, directoryHomeOwnerRef, backboneWorkerRef, retireDirectoryHomeOwner, core, contributorInstancesRef, hostMode, suppressedPluginIdsRef, onManualPluginUnloaded, pluginModuleUrlByIdRef, recordPluginArtifactRebuiltAt, establishPrimarySession, primaryPluginId, pluginArtifactRebuiltAtRef, catalog, uiLocaleRef, uiTerminologyRef, extraWindowInstancesRef }: Pick<ReturnType<typeof usePluginLifecycleState>, "pluginOpInFlightRef" | "loadedPluginsRef" | "dispatch" | "pluginSource" | "sessionRef" | "directoryHomeOwnerRef" | "backboneWorkerRef" | "retireDirectoryHomeOwner" | "contributorInstancesRef" | "hostMode" | "pluginModuleUrlByIdRef" | "recordPluginArtifactRebuiltAt" | "establishPrimarySession" | "primaryPluginId" | "pluginArtifactRebuiltAtRef" | "catalog" | "uiLocaleRef" | "uiTerminologyRef" | "extraWindowInstancesRef"> & Pick<ReturnType<typeof usePluginInstallCallbacks>, "installPlugin"> & { readonly core: ShellCoreAfterDirectoryAndRoute; readonly suppressedPluginIdsRef: { current: Set<string> }; readonly onManualPluginUnloaded?: (pluginId: string, retired?: LoadedProgramState) => void }) {
  const explicitReloadStampRef = useRef(0);
  /** 🔌️ Hot-swaps an already-loaded plugin to a newly built module — mirrors the os-core kernel's
   * `PluginHost::hot_swap_plugin` contract (validate → destroy affected instances → swap → recreate the
   * session if it was this plugin's → release the old module) without inventing a separate one:
   * acquires the new module BEFORE tearing anything down (the old handle keeps serving concurrent
   * traffic during the swap), validates that a session-owning plugin still declares the session's app
   * id, then only commits. Extension-only programs intentionally declare no apps. A validation failure
   * disposes the new lease and leaves the old plugin exactly as it was — nothing destroyed, status back
   * to `"loaded"`. */
  const reloadPlugin = useCallback(
    async (pluginId: string, rebuiltAt?: number, signal: AbortSignal = new AbortController().signal, intent: PluginSelectionIntent = {}): Promise<PluginReloadOutcome> => {
      const suppression = pluginSuppressionFor(suppressedPluginIdsRef.current, intent);
      let acquiredSources = intent.acquiredSources;
      const stillEligible = (): boolean => intent.isSelectionCurrent?.([pluginId], acquiredSources) !== false && (!intent.selectedPluginIds || !suppression.has(pluginId));
      if (!stillEligible()) return "refused";
      if (signal.aborted) return "cancelled";
      if (pluginOpInFlightRef.current.has(pluginId)) return "in-flight";
      if (pluginPrerequisiteReserved(pluginOpInFlightRef.current, pluginId)) return "refused";
      const freshLocal = rebuiltAt === undefined && pluginSource.id.split("+").some(id => id === "dev" || id === "bundled");
      const acquisitionStamp = freshLocal ? Math.max(Date.now(), explicitReloadStampRef.current + 1, (pluginArtifactRebuiltAtRef.current.get(pluginId) ?? 0) + 1) : rebuiltAt;
      if (freshLocal) explicitReloadStampRef.current = acquisitionStamp!;
      const current = loadedPluginsRef.current.find((entry) => entry.handle.pluginId === pluginId);
      if (!current) {
        try {
          const outcome = await installPlugin(pluginId, acquisitionStamp, signal, { ...intent, recordArtifact: !freshLocal });
          return signal.aborted && outcome !== "loaded" && outcome !== "already-loaded" ? "cancelled" : outcome;
        } catch {
          return signal.aborted ? "cancelled" : "failed";
        }
      }
      pluginOpInFlightRef.current.add(pluginId);
      dispatch({ type: "SET_PLUGIN_STATUS", pluginId, value: "reloading" });
      dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId, value: "restarting" });
      let newHandle: PluginWasmHandle | null = null;
      let staged: StagedPluginReplacementV1 | null = null;
      let committed = false;
      let releasePrerequisites: (() => void) | null = null;
      let retirement: ProgramRetirementLeaseV1 | null = null;
      let ownsSession = false;
      const disposeCandidate = async (): Promise<void> => {
        const candidate = staged;
        staged = null;
        newHandle = null;
        if (candidate) try { await candidate.dispose(); } catch (error) { console.warn(`hot-swap ${pluginId} candidate cleanup failed`, error); }
      };
      try {
        staged = await stagePluginReplacementV1(pluginSource, pluginId, acquisitionStamp, signal, intent.announcedModule?.pluginId === pluginId ? intent.announcedModule.moduleUrl : undefined);
        const { acquired } = staged;
        newHandle = staged.handle;
        acquiredSources = acquiredPluginSourcesV1([staged], intent.acquiredSources);
        signal.throwIfAborted();
        for (const dependency of requiredDependencies(newHandle.manifest)) {
          signal.throwIfAborted();
          if (suppression.has(dependency.pluginId)) throw new Error(`program ${pluginId} dependency ${dependency.pluginId} is suppressed`);
          if (loadedPluginsRef.current.some(entry => entry.handle.pluginId === dependency.pluginId)) continue;
          const admitted = await withPluginDependency(pluginOpInFlightRef.current, pluginId, dependency.pluginId, async () => {
            const outcome = await installPlugin(dependency.pluginId, undefined, signal, { ...intent, acquiredSources });
            if (outcome === "in-flight") {
              await pluginOpInFlightRef.current.waitForRelease(dependency.pluginId, signal);
              signal.throwIfAborted();
              return loadedPluginsRef.current.some(entry => entry.handle.pluginId === dependency.pluginId);
            }
            return outcome === "loaded" || outcome === "already-loaded";
          });
          if (!admitted) throw new Error(`program ${pluginId} dependency ${dependency.pluginId} is unavailable`);
        }
        const candidateNode = { pluginId, version: newHandle.manifest.version, dependencies: newHandle.manifest.dependencies };
        const activeNodes = () => localPluginDependencyNodes(loadedPluginsRef.current);
        if (!admitsPluginCandidate(candidateNode, activeNodes())) throw new Error(`program ${pluginId} reload has unsatisfied dependencies`);
        releasePrerequisites = reservePluginPrerequisites(pluginOpInFlightRef.current, candidateNode, activeNodes(), suppression);
        if (!releasePrerequisites) throw new Error(`program ${pluginId} reload has busy dependencies`);
        const activeSession = sessionRef.current;
        ownsSession = activeSession?.pluginId === pluginId;
        const activeAppId = ownsSession ? activeSession?.app.id : undefined;
        if (!reloadRetainsActiveApp(newHandle.manifest.apps, activeAppId)) {
          throw new Error(`program ${pluginId} reload dropped the active session's app "${activeAppId}"`);
        }

        const oldAppIds = new Set(current.manifest.apps.map((app) => app.id));
        const newAppIds = new Set(newHandle.manifest.apps.map((app) => app.id));
        const hotSwapEvent: ProgramHotSwapEvent = {
          pluginId,
          version: newHandle.manifest.version,
          addedApps: [...newAppIds].filter((id) => !oldAppIds.has(id)),
          removedApps: [...oldAppIds].filter((id) => !newAppIds.has(id)),
        };

        const batch = captureStagedPluginReplacementBatchV1([staged], [current.handle]);
        const ownerPluginIds = new Set([pluginId]);
        const owners = captureProgramRetirementOwnersV1(loadedPluginsRef.current, activeSession, ownerPluginIds);
        const currentOwner = (): boolean => !signal.aborted && stillEligible() && admitsPluginCandidate(candidateNode, activeNodes()) && loadedPluginsRef.current.some(entry => entry.handle === current.handle) && sameProgramRetirementOwnersV1(owners, captureProgramRetirementOwnersV1(loadedPluginsRef.current, sessionRef.current, ownerPluginIds));
        retirement = await core.admitProgramRetirementRef.current(owners, currentOwner, { signal, persist: core.persistProgramDocumentRef.current });
        signal.throwIfAborted();
        if (retirement && stillEligible()) {
          try {
            await retirement.retire(() => {
              batch.publish();
              committed = true;
              loadedPluginsRef.current = loadedPluginsRef.current.map(entry => entry.handle === current.handle ? { ...entry, handle: newHandle!, manifest: newHandle!.manifest } : entry);
            });
          } catch (error) {
            if (!committed) throw error;
            console.warn(`hot-swap ${pluginId} predecessor document cleanup failed`, error);
          }
        }
        if (!committed) {
          void disposeCandidate();
          dispatch({ type: "SET_PLUGIN_STATUS", pluginId, value: "loaded" });
          dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId, value: ownsSession ? "running" : "loaded" });
          return signal.aborted ? "cancelled" : "refused";
        }
        const directoryHomeOwner = directoryHomeOwnerRef.current;
        const contributors = retireContributorInstances(contributorInstancesRef.current, entry => entry.handle === current.handle);
        let directory: ReturnType<typeof retireDirectoryHomeOwner> | undefined;
        if (directoryHomeOwner?.plugin === current.handle) {
          directoryHomeOwnerRef.current = null;
          directory = retireDirectoryHomeOwner(directoryHomeOwner, backboneWorkerRef.current);
        }
        core.sealedInstancesRef.current.forget(current.handle);
        void Promise.allSettled([contributors, directory]).then(async results => {
          for (const result of results) if (result.status === "rejected") console.warn(`hot-swap ${pluginId} predecessor instance cleanup failed`, result.reason);
          await current.handle.dispose();
        }).catch(error => console.warn(`hot-swap ${pluginId} predecessor cleanup failed`, error));
        pluginModuleUrlByIdRef.current.set(pluginId, acquired.moduleUrl);
        if (!freshLocal) recordPluginArtifactRebuiltAt(pluginId, acquired.rebuiltAt);
        if (!intent.selectedPluginIds || intent.selectedPluginIds.has(pluginId)) suppressedPluginIdsRef.current.delete(pluginId);
        dispatch({ type: "UPSERT_LOADED_PLUGIN", value: { handle: newHandle, manifest: newHandle.manifest } });
        if (ownsSession && activeSession) {
          dispatch({ type: "SET_SESSION", value: null });
        }
        if (hostMode && activeSession) {
          const currentPanel = parsePanelState(activeSession.viewState);
          const dropped = currentPanel?.spawnedApps.filter((entry) => entry.pluginId === pluginId) ?? [];
          if (currentPanel && dropped.length > 0) {
            const survivingSpawned = currentPanel.spawnedApps.filter((entry) => entry.pluginId !== pluginId);
            const activeSpawnedId = currentPanel.activeSpawnedId && dropped.some((entry) => entry.id === currentPanel.activeSpawnedId) ? undefined : currentPanel.activeSpawnedId;
            const nextPanel = { ...currentPanel, spawnedApps: survivingSpawned, activeSpawnedId };
            dispatch({
              type: "SET_SESSION",
              value: (nextSession) => {
                if (!nextSession) return nextSession;
                const latest = parsePanelState(nextSession.viewState);
                if (!latest) return nextSession;
                const spawnedApps = latest.spawnedApps.filter(entry => !owners.some(owner => owner.session.pluginId === entry.pluginId && owner.session.app.id === entry.appId && owner.session.instanceId === entry.instanceId));
                const activeSpawnedId = spawnedApps.some(entry => entry.id === latest.activeSpawnedId) ? latest.activeSpawnedId : undefined;
                return { ...nextSession, viewState: { ...nextSession.viewState, panelJson: panelJsonFromState({ ...latest, spawnedApps, activeSpawnedId }) } };
              },
            });
          }
        }

        if (ownsSession) await establishPrimarySession(newHandle);
        dispatch({ type: "SET_PLUGIN_STATUS", pluginId, value: "loaded" });
        dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId, value: ownsSession ? "running" : "loaded" });

        return "loaded";
      } catch (error) {
        if (committed) {
          console.warn(`hot-swap ${pluginId} retained its committed handle; predecessor retirement failed`, error);
          dispatch({ type: "SET_PLUGIN_STATUS", pluginId, value: "loaded" });
          dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId, value: ownsSession ? "running" : "loaded" });
        } else {
          void disposeCandidate();
          dispatch({ type: "SET_PLUGIN_STATUS", pluginId, value: "loaded" });
          dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId, value: signal.aborted ? (ownsSession ? "running" : "loaded") : "crashed" });
        }
        return signal.aborted && !committed ? "cancelled" : "failed";
      } finally {
        retirement?.release();
        releasePrerequisites?.();
        pluginOpInFlightRef.current.delete(pluginId);
      }
    },
    [installPlugin, establishPrimarySession, hostMode, pluginSource, retireDirectoryHomeOwner, recordPluginArtifactRebuiltAt],
  );

  /** 🔁️ Atomically replaces the admitted inactive branches after one exact retirement admission. */
  const reloadPluginGroup = useCallback(async (ids: readonly string[], signal: AbortSignal, progress: (completed: number, total: number) => void = () => {}, selectedPluginIds: ReadonlySet<string> = new Set(ids), isSelectionCurrent: PluginSelectionCurrentV1 = () => true) => {
    const suppression = pluginSuppressionFor(suppressedPluginIdsRef.current, { selectedPluginIds });
    const blocked = new Set<string>();
    const result = (outcome: "complete" | "failed" | "refused" | "cancelled", total: number, completed = 0) => ({ outcome, total, completed, blocked: [...blocked].sort() });
    const operations = pluginOpInFlightRef.current;
    const snapshot = [...loadedPluginsRef.current];
    const initial = new Set(ids);
    if (initial.size !== ids.length) return result("refused", ids.length);
    if (!ids.length) return result("complete", 0);
    const existing = new Map(snapshot.map(entry => [entry.handle.pluginId, entry]));
    if (existing.size !== snapshot.length) return result("refused", ids.length);
    const targets = new Set<string>();
    const claims = new Map<string, { current(): boolean; release(): void }>();
    const stages: StagedPluginReplacementV1[] = [];
    const failed = new Set<string>();
    let admittedIds = new Set<string>();
    const releases: (() => void)[] = [];
    let retirement: ProgramRetirementLeaseV1 | null = null;
    let committed = false;
    let outcome: "complete" | "failed" | "refused" = "complete";
    const claim = (id: string): boolean => {
      if (targets.has(id)) return true;
      if (suppression.has(id)) return false;
      if (id === primaryPluginId || existing.get(id)?.catalogModule !== undefined || pluginPrerequisiteReserved(operations, id)) return false;
      const lease = operations.tryClaim(id);
      if (!lease) return false;
      targets.add(id); claims.set(id, lease); return true;
    };
    const sameTargets = (): boolean => {
      const loaded = loadedPluginsRef.current;
      const current = new Map(loaded.map(entry => [entry.handle.pluginId, entry]));
      if (current.size !== loaded.length) return false;
      for (const id of admittedIds) {
        const before = existing.get(id), live = current.get(id);
        if (live?.handle !== before?.handle || live?.manifest !== before?.manifest || live?.catalogModule !== before?.catalogModule) return false;
      }
      return true;
    };
    const protectedOwners = (loaded: readonly LoadedProgramState[]): Set<string> => {
      const protectedIds = new Set([primaryPluginId].filter((id): id is string => !!id));
      for (const owner of captureProgramRetirementOwnersV1(loaded, sessionRef.current)) protectedIds.add(owner.session.pluginId);
      for (const entry of core.openDocumentSessionsRef.current.values()) protectedIds.add(entry.plugin.pluginId);
      for (const entry of contributorInstancesRef.current.values()) protectedIds.add(entry.pluginId);
      if (directoryHomeOwnerRef.current) protectedIds.add(directoryHomeOwnerRef.current.plugin.pluginId);
      for (const entry of loaded) if (pluginHandleHasActiveWorkV1(entry.handle)) protectedIds.add(entry.handle.pluginId);
      return protectedIds;
    };
    const blockedTargets = (loaded: readonly LoadedProgramState[], ids: readonly string[]): string[] => {
      const entries = loaded.map(entry => ({ pluginId: entry.handle.pluginId, moduleUrl: "", dependencies: entry.manifest.dependencies }));
      return planPluginGroupReloadBlocked(entries, ids, new Set(loaded.map(entry => entry.handle.pluginId)), protectedOwners(loaded));
    };
    const inactive = (): boolean => blockedTargets(loadedPluginsRef.current, [...admittedIds]).length === 0;
    try {
      signal.throwIfAborted();
      for (const id of blockedTargets(snapshot, ids)) blocked.add(id);
      const queue = ids.filter(id => !blocked.has(id));
      if (!queue.length) return result("complete", 0);
      const requestedRoots = new Set(queue.filter(id => selectedPluginIds.has(id)));
      const refused = new Set(queue.filter(id => !claim(id)));
      progress(0, queue.length + 1);
      const freshLocal = pluginSource.id.split("+").some(id => id === "dev" || id === "bundled");
      for (let index = 0; index < queue.length; index++) {
        signal.throwIfAborted();
        if (!isSelectionCurrent()) return result("refused", queue.length);
        const id = queue[index]!;
        if (!selectedPluginIds.has(id) && !isSelectionCurrent([id])) refused.add(id);
        if (refused.has(id)) {
          progress(index + 1, queue.length + 1);
          continue;
        }
        const stamp = freshLocal ? Math.max(Date.now(), explicitReloadStampRef.current + 1, (pluginArtifactRebuiltAtRef.current.get(id) ?? 0) + 1) : undefined;
        if (stamp !== undefined) explicitReloadStampRef.current = stamp;
        let stage: StagedPluginReplacementV1;
        try {
          stage = await stagePluginReplacementV1(pluginSource, id, stamp, signal);
        } catch (error) {
          signal.throwIfAborted();
          failed.add(id);
          progress(index + 1, queue.length + 1);
          console.warn(`hot-swap ${id} candidate preparation failed`, error);
          continue;
        }
        stages.push(stage);
        signal.throwIfAborted();
        if (stage.handle.pluginId !== id || stage.handle.manifest.pluginId !== id) return result("refused", queue.length);
        for (const dependency of requiredDependencies(stage.handle.manifest)) {
          if (suppression.has(dependency.pluginId)) { refused.add(id); break; }
          if (targets.has(dependency.pluginId) || existing.has(dependency.pluginId)) continue;
          if (!claim(dependency.pluginId)) { refused.add(id); break; }
          queue.push(dependency.pluginId);
        }
        progress(index + 1, queue.length + 1);
      }
      const active = localPluginDependencyNodes(loadedPluginsRef.current);
      const stagedNodes = stages.map(stage => ({ pluginId: stage.handle.pluginId, version: stage.handle.manifest.version, dependencies: stage.handle.manifest.dependencies }));
      const plan = planPluginGroupReplacement(active, stagedNodes, requestedRoots, new Set([...failed, ...refused]));
      if (!plan) return result(failed.size > 0 ? "failed" : "refused", queue.length);
      const { candidates } = plan;
      for (const id of plan.blocked) blocked.add(id);
      outcome = failed.size > 0 ? "failed" : refused.size > 0 || plan.graphRefused ? "refused" : "complete";
      if (candidates.length === 0) return result(outcome, queue.length);
      admittedIds = new Set(candidates.map(node => node.pluginId));
      const admitted = stages.filter(stage => admittedIds.has(stage.handle.pluginId));
      const proposed = [...active.filter(node => !admittedIds.has(node.pluginId)), ...candidates];
      for (const candidate of candidates) {
        const release = reservePluginPrerequisites(operations, candidate, proposed, suppression, admittedIds);
        if (!release) return result("refused", queue.length);
        releases.push(release);
      }
      const admittedPluginIds = [...admittedIds];
      const acquiredSources = acquiredPluginSourcesV1(admitted);
      const current = (): boolean => !signal.aborted && isSelectionCurrent(admittedPluginIds, acquiredSources) && admittedPluginIds.every(id => !suppression.has(id) && claims.get(id)?.current() === true) && sameTargets() && inactive() && admitsPluginCandidates(candidates, localPluginDependencyNodes(loadedPluginsRef.current));
      if (!current()) return result(signal.aborted ? "cancelled" : "refused", queue.length);
      const owners = captureProgramRetirementOwnersV1(loadedPluginsRef.current, sessionRef.current, admittedIds);
      const batch = captureStagedPluginReplacementBatchV1(admitted, admitted.map(stage => existing.get(stage.handle.pluginId)?.handle));
      retirement = await core.admitProgramRetirementRef.current(owners, current, { signal, persist: core.persistProgramDocumentRef.current });
      if (!retirement || !retirement.current() || !current()) return result(signal.aborted ? "cancelled" : "refused", queue.length);
      const replacements = new Map(admitted.map(stage => [stage.handle.pluginId, stage]));
      const next = loadedPluginsRef.current.map(entry => {
        const replacement = replacements.get(entry.handle.pluginId);
        if (!replacement) return entry;
        replacements.delete(entry.handle.pluginId);
        return { handle: replacement.handle, manifest: replacement.handle.manifest };
      });
      for (const stage of replacements.values()) next.push({ handle: stage.handle, manifest: stage.handle.manifest });
      batch.publish();
      loadedPluginsRef.current = next;
      committed = true;
      dispatch({ type: "REPLACE_LOADED_PLUGINS", value: next });
      for (const stage of admitted) {
        const id = stage.handle.pluginId;
        pluginModuleUrlByIdRef.current.set(id, stage.acquired.moduleUrl);
        if (!freshLocal) recordPluginArtifactRebuiltAt(id, stage.acquired.rebuiltAt);
        if (selectedPluginIds.has(id)) suppressedPluginIdsRef.current.delete(id);
        dispatch({ type: "SET_PLUGIN_STATUS", pluginId: id, value: "loaded" });
        dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId: id, value: "loaded" });
      }
      progress(queue.length + 1, queue.length + 1);
      return result(outcome, queue.length, admitted.length);
    } catch (error) {
      if (committed) { console.warn("plugin group committed with incomplete cleanup", error); return result(outcome, targets.size, admittedIds.size); }
      return result(signal.aborted ? "cancelled" : "failed", ids.length);
    } finally {
      void Promise.allSettled([
        ...stages.filter(stage => !committed || !admittedIds.has(stage.handle.pluginId)).map(async stage => {
          try { await stage.dispose(); } catch (error) { console.warn(`hot-swap ${stage.handle.pluginId} candidate cleanup failed`, error); }
        }),
        ...snapshot.filter(entry => committed && admittedIds.has(entry.handle.pluginId)).map(async entry => {
          try { await entry.handle.dispose(); } catch (error) { console.warn(`hot-swap ${entry.handle.pluginId} predecessor cleanup failed`, error); }
          core.sealedInstancesRef.current.forget(entry.handle);
        }),
      ]);
      try { retirement?.release(); } catch (error) { console.warn("plugin group retirement release failed", error); }
      for (const release of releases.reverse()) try { release(); } catch (error) { console.warn("plugin group prerequisite release failed", error); }
      for (const claim of claims.values()) try { claim.release(); } catch (error) { console.warn("plugin group operation release failed", error); }
    }
  }, [pluginSource, primaryPluginId, recordPluginArtifactRebuiltAt]);

  /** 🔌️ Retires a resident plugin and its instances while protecting the primary plugin, active session,
   * and required dependencies of other resident plugins. */
  const uninstallPlugin = useCallback(
    async (pluginId: string, signal?: AbortSignal, intent: "manual" | "group" | "source" = "manual", sourceCurrent?: () => boolean) => {
      const permitted = (): boolean => !signal?.aborted && (intent === "source" ? sourceCurrent?.() === true : intent === "group" ? sourceCurrent?.() !== false : true);
      if (!permitted()) return;
      if (pluginOpInFlightRef.current.has(pluginId) || pluginPrerequisiteReserved(pluginOpInFlightRef.current, pluginId)) return;
      const current = loadedPluginsRef.current.find((entry) => entry.handle.pluginId === pluginId);
      if (!current) return;
      if (pluginId === primaryPluginId) {
        return;
      }
      if (sessionRef.current?.pluginId === pluginId) {
        return;
      }
      const hasDependents = () => hasRequiredPluginDependent(localPluginDependencyNodes(loadedPluginsRef.current), pluginId);
      if (hasDependents()) return;
      const currentInactiveGroupOwner = (): boolean => intent !== "group" || (!pluginHandleHasActiveWorkV1(current.handle) && !hasDependents() && loadedPluginsRef.current.some(entry => entry.handle === current.handle));
      if (!currentInactiveGroupOwner()) return;
      pluginOpInFlightRef.current.add(pluginId);
      let retirement: ProgramRetirementLeaseV1 | null = null;
      try {
        const ownerPluginIds = new Set([pluginId]);
        const owners = captureProgramRetirementOwnersV1(loadedPluginsRef.current, sessionRef.current, ownerPluginIds);
        if (intent !== "manual" && owners.length > 0) return;
        retirement = await core.admitProgramRetirementRef.current(owners, () => permitted() && currentInactiveGroupOwner() && !hasDependents() && loadedPluginsRef.current.some(entry => entry.handle === current.handle) && sameProgramRetirementOwnersV1(owners, captureProgramRetirementOwnersV1(loadedPluginsRef.current, sessionRef.current, ownerPluginIds)), signal ? { signal, persist: core.persistProgramDocumentRef.current } : undefined);
        if (retirement === null || !permitted() || !await retirement.retire()) return;
        if (intent !== "manual" && (!permitted() || !currentInactiveGroupOwner())) return;
        if (intent !== "group") await retireContributorInstances(contributorInstancesRef.current, (entry) => entry.pluginId === pluginId);
        if (intent !== "manual" && (!permitted() || !currentInactiveGroupOwner())) return;
        if (intent === "group") capturePreparedPluginModuleBatchV1([], [], [current.handle]).publish();
        if (hostMode && sessionRef.current) {
          const activeSession = sessionRef.current;
          const currentPanel = parsePanelState(activeSession.viewState);
          const dropped = currentPanel?.spawnedApps.filter((entry) => entry.pluginId === pluginId) ?? [];
          if (currentPanel && dropped.length > 0) {
            const survivingSpawned = currentPanel.spawnedApps.filter((entry) => entry.pluginId !== pluginId);
            const activeSpawnedId = currentPanel.activeSpawnedId && dropped.some((entry) => entry.id === currentPanel.activeSpawnedId) ? undefined : currentPanel.activeSpawnedId;
            const nextPanel = { ...currentPanel, spawnedApps: survivingSpawned, activeSpawnedId };
            dispatch({
              type: "SET_SESSION",
              value: (nextSession) => {
                if (!nextSession) return nextSession;
                const latest = parsePanelState(nextSession.viewState);
                if (!latest) return nextSession;
                const spawnedApps = latest.spawnedApps.filter(entry => !owners.some(owner => owner.session.pluginId === entry.pluginId && owner.session.app.id === entry.appId && owner.session.instanceId === entry.instanceId));
                const activeSpawnedId = spawnedApps.some(entry => entry.id === latest.activeSpawnedId) ? latest.activeSpawnedId : undefined;
                return { ...nextSession, viewState: { ...nextSession.viewState, panelJson: panelJsonFromState({ ...latest, spawnedApps, activeSpawnedId }) } };
              },
            });
          }
        }
        loadedPluginsRef.current = loadedPluginsRef.current.filter(entry => entry.handle.pluginId !== pluginId);
        if (intent !== "source") {
          suppressedPluginIdsRef.current.add(pluginId);
          onManualPluginUnloaded?.(pluginId, intent === "manual" ? current : undefined);
        }
        dispatch({ type: "REMOVE_LOADED_PLUGIN", pluginId });
        dispatch({ type: "SET_PLUGIN_STATUS", pluginId, value: "available" });
        const forgetModule = (): void => {
          pluginModuleUrlByIdRef.current.delete(pluginId);
          pluginArtifactRebuiltAtRef.current.delete(pluginId);
        };
        const release = async (): Promise<void> => {
          try { await current.handle.dispose(); }
          finally { core.sealedInstancesRef.current.forget(current.handle); }
        };
        if (intent === "group") {
          forgetModule();
          void retireContributorInstances(contributorInstancesRef.current, entry => entry.handle === current.handle)
            .finally(release)
            .catch(error => console.warn(`plugin unload ${pluginId} predecessor cleanup failed`, error));
        } else {
          try { await release(); }
          finally { forgetModule(); }
        }
      } finally {
        retirement?.release();
        pluginOpInFlightRef.current.delete(pluginId);
      }
    },
    [primaryPluginId, hostMode, onManualPluginUnloaded],
  );
  
  const [extensionLedger, setExtensionLedger] = useState(() => readExtensionLedgerV1(core.scope.storage));
  const extensionLedgerRef = useRef(extensionLedger);
  extensionLedgerRef.current = extensionLedger;
  const extensionTargetById = useMemo(() => new Map(catalog.extensions.map((target) => [target.pluginId, target] as const)), [catalog]);
  const extensionIdSet = useMemo(() => new Set(catalog.extensions.map((target) => target.pluginId)), [catalog]);

  const commitExtensionLedger = useCallback((change: ExtensionLedgerEventV1) => {
    commitExtensionLedgerEventV1(core.scope.storage, change);
    setExtensionLedger((ledger) => applyExtensionLedgerEventV1(ledger, change));
  }, [core.scope.storage]);

  const dispatchSpaceExtensionOp = useCallback(async (action: string, args: Record<string, unknown>) => {
    const active = sessionRef.current;
    if (!active) return;
    const pluginEntry = loadedPluginsRef.current.find((entry) => entry.handle.pluginId === active.pluginId);
    if (!pluginEntry) return;
    try {
      const viewState = panelViewContext({
        ...active.viewState,
        locale: uiLocaleRef.current,
        terminology: uiTerminologyRef.current,
        windowInstances: sessionWindowInstances(active.app, extraWindowInstancesRef.current).map((instance) => ({ id: instance.id, windowKindId: instance.windowKindId })),
        activeUtilityByWindowId: buildActiveUtilityByWindowId(core.activeUtilityByWindowIdRef.current),
      });
      const wire = encodeWindowActionInvocation({ ...active, viewState }, { controllerId: active.app.controllerId, action, args }, extraWindowInstancesRef.current);
      await pluginEntry.handle.handleAction(active.instanceId, wire, viewState);
    } catch (error) {
    }
  }, []);
  return { extensionTargetById, commitExtensionLedger, dispatchSpaceExtensionOp, reloadPlugin, reloadPluginGroup, uninstallPlugin, extensionLedger, extensionLedgerRef, extensionIdSet };
}

/** 🧩 Builds the install, uninstall and enable extension callbacks. An install goes to the extension store; the store's
 * availability stream then loads or replaces the module, the same way for this window and every other one. */
export function useExtensionCallbacks({ extensionStoreUrl, extensionFetchAbortRef, pluginOpInFlightRef, extensionTargetById, commitExtensionLedger, dispatchSpaceExtensionOp, extensionRoute, loadedPluginsRef, installPlugin, uninstallPlugin, showTransientNoticeRef, uiLocaleRef }: Pick<ReturnType<typeof usePluginLifecycleState>, "extensionStoreUrl" | "extensionFetchAbortRef" | "pluginOpInFlightRef" | "extensionRoute" | "loadedPluginsRef"> & Pick<ReturnType<typeof usePluginInstallCallbacks>, "installPlugin"> & Pick<ReturnType<typeof usePluginReloadCallbacks>, "extensionTargetById" | "commitExtensionLedger" | "dispatchSpaceExtensionOp" | "uninstallPlugin"> & Pick<ShellCoreAfterDirectoryAndRoute, "showTransientNoticeRef" | "uiLocaleRef">) {
  /** 📒️ Records an installed extension on the ledger and the space document. */
  const recordExtension = useCallback(
    (extensionId: string, version: string, sourceUri: string, packageHash: string) => {
      const entry = { extensionId, version, sourceUri, packageHash, enabled: true, extendsHost: extensionTargetById.get(extensionId)?.extends ?? "unscoped" };
      commitExtensionLedger({ event: "recorded", entry });
      void dispatchSpaceExtensionOp("installExtension", { ...entry });
    },
    [commitExtensionLedger, dispatchSpaceExtensionOp, extensionTargetById],
  );

  /** 🚫️ Says why a package was refused. */
  const refuseExtension = useCallback((reason: string) => {
    showTransientNoticeRef.current(extensionInstallRefusalTextV1(reason, uiLocaleRef.current), "error", "extension.refused");
  }, []);

  /** 📮️ Hands one package to the store; answers the installed record, or throws the store's reason. */
  const storeExtension = useCallback(
    async (contentType: string, body: BodyInit) => {
      const response = await fetch(extensionStoreUrl("/install"), { method: "POST", headers: { "content-type": contentType }, body, signal: extensionFetchAbortRef.current.signal });
      const answer = (await response.json()) as { extensionId: string; version: string; packageHash?: string; error?: string };
      if (!response.ok) throw new Error(answer.error ?? `${response.status}`);
      return answer;
    },
    [extensionStoreUrl],
  );

  /** 🧩️ Installs an extension package from a URL through the store, or else the build's own module of that id. */
  const installExtension = useCallback(
    async (sourceUri: string) => {
      if (extensionRoute === undefined) return;
      let refusal: string;
      try {
        const installed = await storeExtension("application/json", JSON.stringify({ url: sourceUri }));
        recordExtension(installed.extensionId, installed.version, sourceUri, installed.packageHash ?? "");
        return;
      } catch (error) {
        refusal = error instanceof Error ? error.message : String(error);
      }
      const extensionId = sourceUri.split("/").filter(Boolean).pop()?.replace(/\.sxt$/i, "") ?? "";
      if (!extensionId) return;
      try {
        const outcome = await installPlugin(extensionId, undefined, extensionFetchAbortRef.current.signal, { allowUnlisted: true, selectedPluginIds: new Set([extensionId]) });
        const handle = loadedPluginsRef.current.find(entry => entry.handle.pluginId === extensionId)?.handle;
        if ((outcome !== "loaded" && outcome !== "already-loaded") || !handle) {
          refuseExtension(refusal);
          return;
        }
        recordExtension(extensionId, handle.manifest.version, sourceUri, "");
      } catch {
        refuseExtension(refusal);
      }
    },
    [storeExtension, recordExtension, refuseExtension, installPlugin, extensionRoute],
  );

  /** 🧩️ Installs an extension package from a local `.sxt` / `.semio` file via the extension store. */
  const installExtensionFromFile = useCallback(
    async (file: File) => {
      if (extensionRoute === undefined) return;
      try {
        const installed = await storeExtension("application/octet-stream", await file.arrayBuffer());
        recordExtension(installed.extensionId, installed.version, `file:${file.name}`, installed.packageHash ?? "");
      } catch (error) {
        refuseExtension(error instanceof Error ? error.message : String(error));
      }
    },
    [storeExtension, recordExtension, refuseExtension, extensionRoute],
  );

  /** 🧩️ Unloads an extension, drops it from the ledger, and best-effort asks the store / space
   * document to forget it. */
  const uninstallExtension = useCallback(
    async (extensionId: string) => {
      if (extensionRoute === undefined || pluginOpInFlightRef.current.has(extensionId)) return;
      await uninstallPlugin(extensionId);
      if (loadedPluginsRef.current.some(entry => entry.handle.pluginId === extensionId)) return;
      commitExtensionLedger({ event: "forgotten", extensionId });
      void dispatchSpaceExtensionOp("uninstallExtension", { extensionId });
      try {
        await fetch(extensionStoreUrl(`/install?extensionId=${encodeURIComponent(extensionId)}`), { method: "DELETE", signal: extensionFetchAbortRef.current.signal });
      } catch {}
    },
    [commitExtensionLedger, dispatchSpaceExtensionOp, uninstallPlugin, extensionRoute],
  );

  /** 🧩️ Toggles whether an installed extension's contributions are pushed to host plugins. */
  const setExtensionEnabled = useCallback(
    async (extensionId: string, enabled: boolean) => {
      commitExtensionLedger({ event: "enabledSet", extensionId, enabled, extendsHost: extensionTargetById.get(extensionId)?.extends ?? "unscoped" });
      void dispatchSpaceExtensionOp("setExtensionEnabled", { extensionId, enabled });
    },
    [commitExtensionLedger, dispatchSpaceExtensionOp, extensionTargetById],
  );
  return { installExtension, installExtensionFromFile, uninstallExtension, setExtensionEnabled };
}
