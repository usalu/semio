/** 🔄️ The plugin reload, space extension operation and extension install, uninstall and enable callbacks. */
import { admitsPluginCandidate, admitsPluginCandidates, hasRequiredPluginDependent, localPluginDependencyNodes, pluginPrerequisiteReserved, reservePluginPrerequisites, withPluginDependency } from "../candidate-dependencies.ts";
import { captureProgramRetirementOwnersV1, sameProgramRetirementOwnersV1, type ProgramRetirementLeaseV1 } from "../../🚪️program-retirement/🟦️.ts";
import { useCallback, useMemo, useRef, useState } from "../../../⚛️react-port/🟦️.ts";
import { requiredDependencies, type ProgramHotSwapEvent, retireContributorInstances, panelViewContext } from "@semio-tech/framework";
import { type PluginInstallOutcome } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { captureStagedPluginReplacementBatchV1, stagePluginReplacementV1, type StagedPluginReplacementV1 } from "./staged-replacement.ts";
import { buildActiveUtilityByWindowId, sessionWindowInstances } from "../../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { panelJsonFromState, parsePanelState } from "../../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import { type PluginWasmHandle } from "../../../🔌️PluginRuntime/🟦️.tsx";
import { encodeWindowActionInvocation } from "../../📨️window-invocation/🟦️.ts";
import { reloadRetainsActiveApp } from "../../🔐️identity-binding/🟦️.ts";
import type { ShellCoreAfterDirectoryAndRoute } from "../../🛂️directory-route/🟦️.ts";
import type { usePluginInstallCallbacks, usePluginLifecycleState } from "../🧱️lifecycle-state-and-install/🟦️.ts";
import { applyExtensionLedgerEventV1, commitExtensionLedgerEventV1, extensionInstallRefusalTextV1, readExtensionLedgerV1, type ExtensionLedgerEventV1 } from "../../../🛠️ShellHelpers/🧩️extension-lifecycle/🟦️.ts";

/** 🔄️ A reload shares install outcomes and also reports retirement refusal or cancellation. */
export type PluginReloadOutcome = PluginInstallOutcome | "refused" | "cancelled";

/** 🔁 Builds the reload plugin callback and the space extension operation dispatcher. */
export function usePluginReloadCallbacks({ pluginOpInFlightRef, loadedPluginsRef, installPlugin, dispatch, pluginSource, sessionRef, directoryHomeOwnerRef, backboneWorkerRef, retireDirectoryHomeOwner, core, contributorInstancesRef, hostMode, suppressedPluginIdsRef, pluginModuleUrlByIdRef, recordPluginArtifactRebuiltAt, establishPrimarySession, primaryPluginId, pluginArtifactRebuiltAtRef, catalog, uiLocaleRef, uiTerminologyRef, extraWindowInstancesRef }: Pick<ReturnType<typeof usePluginLifecycleState>, "pluginOpInFlightRef" | "loadedPluginsRef" | "dispatch" | "pluginSource" | "sessionRef" | "directoryHomeOwnerRef" | "backboneWorkerRef" | "retireDirectoryHomeOwner" | "contributorInstancesRef" | "hostMode" | "pluginModuleUrlByIdRef" | "recordPluginArtifactRebuiltAt" | "establishPrimarySession" | "primaryPluginId" | "pluginArtifactRebuiltAtRef" | "catalog" | "uiLocaleRef" | "uiTerminologyRef" | "extraWindowInstancesRef"> & Pick<ReturnType<typeof usePluginInstallCallbacks>, "installPlugin"> & { readonly core: ShellCoreAfterDirectoryAndRoute; readonly suppressedPluginIdsRef: { current: Set<string> } }) {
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
    async (pluginId: string, rebuiltAt?: number, signal: AbortSignal = new AbortController().signal, options: { readonly allowSuppressed?: boolean } = {}): Promise<PluginReloadOutcome> => {
      const { allowSuppressed = false } = options;
      if (signal.aborted) return "cancelled";
      if (pluginOpInFlightRef.current.has(pluginId)) return "in-flight";
      if (pluginPrerequisiteReserved(pluginOpInFlightRef.current, pluginId)) return "refused";
      const freshLocal = rebuiltAt === undefined && pluginSource.id.split("+").some(id => id === "dev" || id === "bundled");
      const acquisitionStamp = freshLocal ? Math.max(Date.now(), explicitReloadStampRef.current + 1, (pluginArtifactRebuiltAtRef.current.get(pluginId) ?? 0) + 1) : rebuiltAt;
      if (freshLocal) explicitReloadStampRef.current = acquisitionStamp!;
      const current = loadedPluginsRef.current.find((entry) => entry.handle.pluginId === pluginId);
      if (!current) {
        try {
          const outcome = await installPlugin(pluginId, acquisitionStamp, signal, { recordArtifact: !freshLocal, allowSuppressed });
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
        staged = await stagePluginReplacementV1(pluginSource, pluginId, acquisitionStamp, signal);
        const { acquired } = staged;
        newHandle = staged.handle;
        signal.throwIfAborted();
        for (const dependency of requiredDependencies(newHandle.manifest)) {
          signal.throwIfAborted();
          if (!allowSuppressed && suppressedPluginIdsRef.current.has(dependency.pluginId)) throw new Error(`program ${pluginId} dependency ${dependency.pluginId} is suppressed`);
          if (loadedPluginsRef.current.some(entry => entry.handle.pluginId === dependency.pluginId)) continue;
          const admitted = await withPluginDependency(pluginOpInFlightRef.current, pluginId, dependency.pluginId, async () => {
            const outcome = await installPlugin(dependency.pluginId, undefined, signal, { allowSuppressed });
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
        releasePrerequisites = reservePluginPrerequisites(pluginOpInFlightRef.current, candidateNode, activeNodes(), allowSuppressed ? undefined : suppressedPluginIdsRef.current);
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

        const ownerPluginIds = new Set([pluginId]);
        const owners = captureProgramRetirementOwnersV1(loadedPluginsRef.current, activeSession, ownerPluginIds);
        const currentOwner = (): boolean => !signal.aborted && admitsPluginCandidate(candidateNode, activeNodes()) && loadedPluginsRef.current.some(entry => entry.handle === current.handle) && sameProgramRetirementOwnersV1(owners, captureProgramRetirementOwnersV1(loadedPluginsRef.current, sessionRef.current, ownerPluginIds));
        retirement = await core.admitProgramRetirementRef.current(owners, currentOwner);
        signal.throwIfAborted();
        if (retirement === null || !await retirement.retire()) {
          await disposeCandidate();
          dispatch({ type: "SET_PLUGIN_STATUS", pluginId, value: "loaded" });
          dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId, value: ownsSession ? "running" : "loaded" });
          return signal.aborted ? "cancelled" : "refused";
        }
        const directoryHomeOwner = directoryHomeOwnerRef.current;
        if (directoryHomeOwner?.plugin.pluginId === pluginId) {
          directoryHomeOwnerRef.current = null;
          const worker = backboneWorkerRef.current;
          try { await retireDirectoryHomeOwner(directoryHomeOwner, worker); } catch (error) { console.warn(`hot-swap ${pluginId} directory cleanup failed`, error); }
        }

        await retireContributorInstances(contributorInstancesRef.current, (entry) => entry.pluginId === pluginId);
        try { await current.handle.dispose(); } catch (error) { console.warn(`hot-swap ${pluginId} predecessor cleanup failed`, error); }
        core.sealedInstancesRef.current.forget(current.handle);
        staged.publish();
        committed = true;
        pluginModuleUrlByIdRef.current.set(pluginId, acquired.moduleUrl);
        if (!freshLocal) recordPluginArtifactRebuiltAt(pluginId, acquired.rebuiltAt);
        loadedPluginsRef.current = loadedPluginsRef.current.map(entry => entry.handle === current.handle ? { ...entry, handle: newHandle!, manifest: newHandle!.manifest } : entry);
        suppressedPluginIdsRef.current.delete(pluginId);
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
          await disposeCandidate();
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

  /** 🔁️ Atomically replaces an inactive local group after one exact retirement admission. */
  const reloadPluginGroup = useCallback(async (ids: readonly string[], signal: AbortSignal, progress: (completed: number, total: number) => void = () => {}) => {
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
    const releases: (() => void)[] = [];
    let retirement: ProgramRetirementLeaseV1 | null = null;
    let committed = false;
    const claim = (id: string): boolean => {
      if (targets.has(id)) return true;
      if (id === primaryPluginId || existing.get(id)?.catalogModule !== undefined || pluginPrerequisiteReserved(operations, id)) return false;
      const lease = operations.tryClaim(id);
      if (!lease) return false;
      targets.add(id); claims.set(id, lease); return true;
    };
    const sameResidents = (): boolean => loadedPluginsRef.current.length === snapshot.length && snapshot.every((entry, index) => {
      const live = loadedPluginsRef.current[index];
      return live !== undefined && live.handle === entry.handle && live.manifest === entry.manifest && live.catalogModule === entry.catalogModule;
    });
    const inactive = (): boolean => {
      if (directoryHomeOwnerRef.current && targets.has(directoryHomeOwnerRef.current.plugin.pluginId)) return false;
      if ([...core.openDocumentSessionsRef.current.values()].some(entry => targets.has(entry.plugin.pluginId))) return false;
      if ([...contributorInstancesRef.current.values()].some(entry => targets.has(entry.pluginId))) return false;
      return captureProgramRetirementOwnersV1(loadedPluginsRef.current, sessionRef.current, targets).length === 0;
    };
    try {
      signal.throwIfAborted();
      const selected = new Set(ids);
      if (primaryPluginId && selected.has(primaryPluginId)) blocked.add(primaryPluginId);
      for (const owner of captureProgramRetirementOwnersV1(snapshot, sessionRef.current, selected)) blocked.add(owner.session.pluginId);
      for (const entry of core.openDocumentSessionsRef.current.values()) if (selected.has(entry.plugin.pluginId)) blocked.add(entry.plugin.pluginId);
      for (const entry of contributorInstancesRef.current.values()) if (selected.has(entry.pluginId)) blocked.add(entry.pluginId);
      if (directoryHomeOwnerRef.current && selected.has(directoryHomeOwnerRef.current.plugin.pluginId)) blocked.add(directoryHomeOwnerRef.current.plugin.pluginId);
      const queue = ids.filter(id => !blocked.has(id));
      if (!queue.length) return result("complete", 0);
      for (const id of queue) if (!claim(id)) return result("refused", queue.length);
      progress(0, queue.length + 1);
      const freshLocal = pluginSource.id.split("+").some(id => id === "dev" || id === "bundled");
      for (let index = 0; index < queue.length; index++) {
        signal.throwIfAborted();
        const id = queue[index]!;
        const stamp = freshLocal ? Math.max(Date.now(), explicitReloadStampRef.current + 1, (pluginArtifactRebuiltAtRef.current.get(id) ?? 0) + 1) : undefined;
        if (stamp !== undefined) explicitReloadStampRef.current = stamp;
        const stage = await stagePluginReplacementV1(pluginSource, id, stamp, signal);
        stages.push(stage);
        signal.throwIfAborted();
        if (stage.handle.pluginId !== id || stage.handle.manifest.pluginId !== id) return result("refused", queue.length);
        for (const dependency of requiredDependencies(stage.handle.manifest)) {
          if (targets.has(dependency.pluginId) || existing.has(dependency.pluginId)) continue;
          if (!claim(dependency.pluginId)) return result("refused", queue.length);
          queue.push(dependency.pluginId);
        }
        progress(stages.length, queue.length + 1);
      }
      const candidates = stages.map(stage => ({ pluginId: stage.handle.pluginId, version: stage.handle.manifest.version, dependencies: stage.handle.manifest.dependencies }));
      const active = localPluginDependencyNodes(snapshot);
      if (!admitsPluginCandidates(candidates, active)) return result("refused", queue.length);
      const proposed = [...active.filter(node => !targets.has(node.pluginId)), ...candidates];
      for (const candidate of candidates) {
        const release = reservePluginPrerequisites(operations, candidate, proposed, undefined, targets);
        if (!release) return result("refused", queue.length);
        releases.push(release);
      }
      const current = (): boolean => !signal.aborted && [...claims.values()].every(claim => claim.current()) && sameResidents() && inactive() && admitsPluginCandidates(candidates, localPluginDependencyNodes(loadedPluginsRef.current));
      if (!current()) return result(signal.aborted ? "cancelled" : "refused", queue.length);
      const owners = captureProgramRetirementOwnersV1(snapshot, sessionRef.current, targets);
      const batch = captureStagedPluginReplacementBatchV1(stages, stages.map(stage => existing.get(stage.handle.pluginId)?.handle));
      retirement = await core.admitProgramRetirementRef.current(owners, current, { signal, persist: core.persistProgramDocumentRef.current });
      if (!retirement || !retirement.current() || !current()) return result(signal.aborted ? "cancelled" : "refused", queue.length);
      const replacements = new Map(stages.map(stage => [stage.handle.pluginId, stage]));
      const next = snapshot.map(entry => {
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
      for (const stage of stages) {
        const id = stage.handle.pluginId;
        pluginModuleUrlByIdRef.current.set(id, stage.acquired.moduleUrl);
        if (!freshLocal) recordPluginArtifactRebuiltAt(id, stage.acquired.rebuiltAt);
        suppressedPluginIdsRef.current.delete(id);
        dispatch({ type: "SET_PLUGIN_STATUS", pluginId: id, value: "loaded" });
        dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId: id, value: "loaded" });
      }
      progress(queue.length + 1, queue.length + 1);
      return result("complete", queue.length, queue.length);
    } catch (error) {
      if (committed) { console.warn("plugin group committed with incomplete cleanup", error); return result("complete", stages.length, stages.length); }
      return result(signal.aborted ? "cancelled" : "failed", ids.length);
    } finally {
      if (!committed) await Promise.allSettled(stages.map(stage => stage.dispose()));
      else await Promise.allSettled(snapshot.filter(entry => targets.has(entry.handle.pluginId)).map(async entry => {
        try { await entry.handle.dispose(); } catch (error) { console.warn(`hot-swap ${entry.handle.pluginId} predecessor cleanup failed`, error); }
        core.sealedInstancesRef.current.forget(entry.handle);
      }));
      try { retirement?.release(); } catch (error) { console.warn("plugin group retirement release failed", error); }
      for (const release of releases.reverse()) try { release(); } catch (error) { console.warn("plugin group prerequisite release failed", error); }
      for (const claim of claims.values()) try { claim.release(); } catch (error) { console.warn("plugin group operation release failed", error); }
    }
  }, [pluginSource, primaryPluginId, recordPluginArtifactRebuiltAt]);

  /** 🔌️ Retires a resident plugin and its instances while protecting the primary plugin, active session,
   * and required dependencies of other resident plugins. */
  const uninstallPlugin = useCallback(
    async (pluginId: string) => {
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
      pluginOpInFlightRef.current.add(pluginId);
      let retirement: ProgramRetirementLeaseV1 | null = null;
      try {
        const ownerPluginIds = new Set([pluginId]);
        const owners = captureProgramRetirementOwnersV1(loadedPluginsRef.current, sessionRef.current, ownerPluginIds);
        retirement = await core.admitProgramRetirementRef.current(owners, () => !hasDependents() && loadedPluginsRef.current.some(entry => entry.handle === current.handle) && sameProgramRetirementOwnersV1(owners, captureProgramRetirementOwnersV1(loadedPluginsRef.current, sessionRef.current, ownerPluginIds)));
        if (retirement === null || !await retirement.retire()) return;
        await retireContributorInstances(contributorInstancesRef.current, (entry) => entry.pluginId === pluginId);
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
        dispatch({ type: "REMOVE_LOADED_PLUGIN", pluginId });
        dispatch({ type: "SET_PLUGIN_STATUS", pluginId, value: "available" });
        try {
          await current.handle.dispose();
        } finally {
          core.sealedInstancesRef.current.forget(current.handle);
          pluginModuleUrlByIdRef.current.delete(pluginId);
          pluginArtifactRebuiltAtRef.current.delete(pluginId);
        }
      } finally {
        retirement?.release();
        pluginOpInFlightRef.current.delete(pluginId);
      }
    },
    [primaryPluginId, hostMode],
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
        const outcome = await installPlugin(extensionId, undefined, extensionFetchAbortRef.current.signal, { allowUnlisted: true, allowSuppressed: true });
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
