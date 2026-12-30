import { versionSatisfies } from "@semio-tech/framework-kernel/plugin-graph";
import { SuppressedPluginInstalls, prepareWithRequiredOwners } from "./manual-suppression.ts";
import { admittedHubSourceSuppressed, admittedPluginModules, bootAbort, browserExtensionStoreConfigured, closed, closing, consumedTopics, diagnosticsStamp, explicitPluginModules, failed, frameTurns, hubPluginOwnerAuthority, hubPluginGenerationAvailable, hubPluginDiscoveryAvailable, manualPluginSuppression, onDemandActivator, onDemandModules, scope, suspensionLedger, typedMediaPlugins, workerCatalog } from "./🧵️state/🟦️.ts";
import type { BrowserFrameUiMessage } from "../🚚️browser-frame-transport/📋️contract/🟦️.ts";
import { receive } from "./📨️receive/🟦️.ts";
import { requestFault } from "./🧯️close-and-fault/🟦️.ts";
import { declareBootSubphase, monitoredSuspension } from "./⏱️steps-and-reporting/🟦️.ts";
import { acquireHubPluginGeneration, requestHostIo } from "./📦️assets-and-host-io/🟦️.ts";
import { rasterizeIconSvgPreview } from "./🖼️icon-svg-preview/🟦️.ts";
import { createLazyPluginInstallDoor, publishLazyPrepared, replacePluginOwner } from "./🧩️lazy-install/🟦️.ts";
import { loadPluginModule, preparePluginModule, publishWgpuPluginBatchV1, wgpuPluginHasActiveWorkV1, wgpuPluginReadyV1 } from "../🐚️plugin-bridge/🔌️plugin-module-loader/🟦️.ts";
import { provePluginComponents } from "../🐚️plugin-bridge/🔌️plugin-module-loader/reload-proof.ts";
import { getShardClient } from "../🐚️plugin-bridge/🧵️shard-and-actor-calls/🟦️.ts";
import { framePluginBridge as pluginHandleForBridge } from "./📤️segmented-download/bridge.ts";
import { admitOnDemandRequest, fetchPackageDescriptor, requiredDependencies, onDemandStatusAnnouncement, onDemandStatusLabel } from "@semio-tech/framework";
import { componentPackageReceiptSource } from "@semio-tech/framework-plugin/receipt";
import { installWgpuDynamicExtensionDoor, parseWgpuExtensionStoreRoster, type WgpuDynamicExtensionRecord } from "../🧩️dynamic-extension/🟦️.ts";
import { admittedWgpuPluginModule, type WgpuAdmittedPluginModule } from "../🧩️plugin-modules/🟦️.ts";
import { planScopedRetirementSelection, reservePluginReloadOwners, retirePluginSelection, stagePluginReplacements } from "./plugin-reload.ts";
import { createDetachedPluginRetirements } from "../../../🧱️elements/🔌️PluginRuntime/🪢️handle-scope/detached-retirement.ts";

scope.onmessage = (event: MessageEvent<BrowserFrameUiMessage>) => void receive(event.data);

/** 🧯️ Last-resort seam for a throw that escapes every awaited step — a trap raised inside a wasm
 * callback the renderer scheduled itself, or a rejection nothing awaited. Without this the UI isolate only
 * sees `worker.onerror`'s bare message as `worker-message-failed`, with no stack and no code to triage; the
 * protocol already carries a typed fault, so route it there instead and let the close ladder run. */
scope.onerror = (event) => {
  const error = event instanceof ErrorEvent ? event : undefined;
  const stack = error?.error instanceof Error ? `\n${error.error.stack ?? ""}` : "";
  requestFault("worker-uncaught", `${error?.message ?? "uncaught worker error"} (${error?.filename ?? "?"}:${error?.lineno ?? 0}:${error?.colno ?? 0})${stack}`);
  return true;
};

scope.onunhandledrejection = (event) => {
  const reason = (event as PromiseRejectionEvent).reason;
  requestFault("worker-unhandled-rejection", reason instanceof Error ? `${reason.message}\n${reason.stack ?? ""}` : String(reason));
};

(globalThis as { semioDeclareBootSubphase?: typeof declareBootSubphase }).semioDeclareBootSubphase = declareBootSubphase;

(globalThis as { semioWgpuHostIo?: typeof requestHostIo }).semioWgpuHostIo = requestHostIo;
(globalThis as { semioWgpuRasterizeIconSvg?: typeof rasterizeIconSvgPreview }).semioWgpuRasterizeIconSvg = rasterizeIconSvgPreview;

/** 🧩️ The door the browser wgpu shell's `install_plugin` calls (`🌉️ProgramBridge/🎯️targets/🧊️wgpu/🦀️.rs`'s
 * `install_js_plugin`). It mounts through the SAME `loadPluginModule`/`pluginHandleForBridge` pair
 * {@link mountPluginHandles} uses, under the same `monitoredSuspension` watchdog declaration, so a
 * lazily installed plugin is indistinguishable from an eagerly mounted one once it lands. The module
 * url comes from the catalog rather than the boot plan on purpose: the whole point is reaching a
 * plugin the boot plan did NOT name. */
const retiringPlugins = new Set<string>();
const detachedPluginRetirements = createDetachedPluginRetirements(bootAbort.signal, error => console.error("WGPU detached plugin retirement failed", error));
let retirementInProgress = false;
type ActivePluginReload = { operation: string; abort: AbortController; storeDelta?: boolean; cancel?: () => void; allowsIndependentRetirement?: true; progress?: readonly [number, number] };
let activeReload: ActivePluginReload | undefined;
let onDemandRequests = 0;
let mountingPlugins = 0;
const suppressedInstalls = new SuppressedPluginInstalls<Awaited<ReturnType<typeof loadPluginModule>>>(error => console.error("suppressed plugin disposal failed", error));
type SelectedPluginSource = { readonly url: string; readonly hubAuthority?: string };
const selectedModuleSource = (pluginId: string, explicit: boolean): SelectedPluginSource | undefined => {
  const admitted = admittedPluginModules.get(pluginId);
  const local = explicitPluginModules?.find(row => row.pluginId === pluginId)?.moduleUrl ?? workerCatalog?.moduleUrl(pluginId) ?? workerCatalog?.extensionModuleUrl(pluginId);
  if (admitted && (explicit || !admittedHubSourceSuppressed(pluginId))) return { url: admitted.moduleUrl, ...(admitted.hubAuthority ? { hubAuthority: admitted.hubAuthority } : {}) };
  return local ? { url: local } : admitted ? { url: admitted.moduleUrl, ...(admitted.hubAuthority ? { hubAuthority: admitted.hubAuthority } : {}) } : undefined;
};
const selectedSourceSuppressed = (pluginId: string, source: SelectedPluginSource | undefined): boolean => source?.hubAuthority ? manualPluginSuppression.suppressedFromHub(source.hubAuthority, pluginId) : manualPluginSuppression.contains(pluginId);
const lazyPluginInstalls = createLazyPluginInstallDoor({
  moduleUrl: selectedModuleSource,
  mount: async (pluginId, source, operationSignal, explicit) => {
    const moduleUrl = source.url;
    if (!explicit && selectedSourceSuppressed(pluginId, source)) throw new Error(`plugin-install.suppressed: ${pluginId}`);
    if (retiringPlugins.has(pluginId)) throw new Error(`plugin-install.retiring: ${pluginId}`);
    mountingPlugins++;
    try {
      if (closed || closing || failed) throw new Error("plugin-install.closing: the frame Worker is closing");
      operationSignal.throwIfAborted();
      const mounted = typedMediaPlugins.get(pluginId);
      if (mounted) {
        if (!wgpuPluginReadyV1(mounted)) throw new Error(`plugin-install.retirement-pending: ${pluginId}`);
        return pluginHandleForBridge(mounted);
      }
      if (selectedSourceSuppressed(pluginId, source)) {
        const signal = AbortSignal.any([bootAbort.signal, operationSignal]);
        return await suppressedInstalls.stage(
          pluginId,
          prepareWithRequiredOwners(
            monitoredSuspension(`plugin-install:${pluginId}`, () => preparePluginModule(pluginId, moduleUrl, signal, undefined, consumedTopics(pluginId), undefined, () => frameTurns?.requestRuntimeWake()), suspensionLedger),
            signal, owner => requiredDependencies(owner.manifest),
            async (dependency, ownerSignal) => {
              if (selectedSourceSuppressed(dependency.pluginId, selectedModuleSource(dependency.pluginId, false))) throw new Error(`plugin-install.suppressed-prerequisite: ${dependency.pluginId}`);
              let resident = typedMediaPlugins.get(dependency.pluginId);
              if (!resident) {
                await onDemandActivator?.request({ kind: "plugin", pluginId: dependency.pluginId }, ownerSignal);
                ownerSignal.throwIfAborted();
                resident = typedMediaPlugins.get(dependency.pluginId);
              }
              if (!resident || !wgpuPluginReadyV1(resident) || dependency.version !== undefined && !versionSatisfies(resident.manifest.version, dependency.version)) throw new Error(`plugin-install.prerequisite-unavailable: ${dependency.pluginId}`);
            },
          ),
          signal, pluginHandleForBridge,
          module => {
            const deferred = onDemandActivator?.markAdmitted(pluginId) ?? false;
            typedMediaPlugins.set(pluginId, module);
            const sourceAuthority = source.hubAuthority;
            if (sourceAuthority) hubPluginOwnerAuthority.set(module, sourceAuthority);
            if (deferred) onDemandModules.set(pluginId, module);
            const authority = source.hubAuthority;
            if (authority) manualPluginSuppression.committedFromHub(authority, pluginId); else manualPluginSuppression.committed(pluginId, true);
          },
        );
      }
      if (!onDemandModules.has(pluginId) && !selectedSourceSuppressed(pluginId, source) && (!admittedHubSourceSuppressed(pluginId) || !!source.hubAuthority)) {
        const outcome = await onDemandActivator?.request({ kind: "plugin", pluginId }, operationSignal);
        if (outcome !== undefined && outcome.requested.length > 0 && !outcome.active.includes(pluginId)) throw new Error(`plugin-install.unavailable: ${pluginId}`);
      }
      operationSignal.throwIfAborted();
      const existing = onDemandModules.get(pluginId);
      if (existing) {
        if (!wgpuPluginReadyV1(existing)) throw new Error(`plugin-install.retirement-pending: ${pluginId}`);
        const handle = pluginHandleForBridge(existing);
        typedMediaPlugins.set(pluginId, existing);
        if (explicit) { const authority = source.hubAuthority; if (authority) manualPluginSuppression.committedFromHub(authority, pluginId); else manualPluginSuppression.committed(pluginId, true); }
        return handle;
      }
      const signal = AbortSignal.any([bootAbort.signal, operationSignal]);
      return await publishLazyPrepared(
        monitoredSuspension(`plugin-install:${pluginId}`, () => preparePluginModule(pluginId, moduleUrl, signal, undefined, consumedTopics(pluginId), undefined, () => frameTurns?.requestRuntimeWake()), suspensionLedger),
        signal,
        module => {
          const handle = pluginHandleForBridge(module);
          if (manualPluginSuppression.contains(pluginId)) onDemandActivator?.markAdmitted(pluginId);
          typedMediaPlugins.set(pluginId, module);
          const sourceAuthority = source.hubAuthority;
          if (sourceAuthority) hubPluginOwnerAuthority.set(module, sourceAuthority);
          if (explicit) { const authority = source.hubAuthority; if (authority) manualPluginSuppression.committedFromHub(authority, pluginId); else manualPluginSuppression.committed(pluginId, true); }
          return handle;
        },
        () => { if (!explicit && selectedSourceSuppressed(pluginId, source)) throw new Error(`plugin-install.suppressed: ${pluginId}`); },
      );
    } finally { mountingPlugins--; }
  },
  progress: (pluginId, phase) => {
    if (diagnosticsStamp === true) console.debug(`[TRACE] wgpu lazy plugin install ${pluginId} ${phase}`);
  },
});

(globalThis as { semioWgpuInstallPlugin?: (pluginId: string, explicit: boolean) => Promise<unknown> }).semioWgpuInstallPlugin = (pluginId, explicit) => retiringPlugins.size ? Promise.reject(new Error("plugin-install.retiring: plugin retirement is in progress")) : suppressedInstalls.has(pluginId) ? Promise.reject(new Error(`plugin-install.pending: ${pluginId}`)) : explicit !== true && selectedSourceSuppressed(pluginId, selectedModuleSource(pluginId, false)) ? Promise.reject(new Error(`plugin-install.suppressed: ${pluginId}`)) : lazyPluginInstalls.install(pluginId, explicit === true);

(globalThis as { semioWgpuSettlePluginInstall?: (pluginId: string, bridge: unknown, accept: boolean) => boolean }).semioWgpuSettlePluginInstall = (pluginId, bridge, accept) => {
  if (suppressedInstalls.owns(bridge)) return suppressedInstalls.settle(pluginId, bridge, accept);
  const owner = typedMediaPlugins.get(pluginId), authority = owner && hubPluginOwnerAuthority.get(owner);
  return !accept || (authority ? !manualPluginSuppression.suppressedFromHub(authority, pluginId) : !manualPluginSuppression.contains(pluginId));
};

function recordPluginRetirement(id: string, authority: string | undefined): void {
  if (authority === undefined) manualPluginSuppression.retired(id);
  else manualPluginSuppression.retiredFromHub(authority, id);
  if (authority === undefined || admittedPluginModules.get(id)?.hubAuthority === authority) onDemandActivator?.invalidate(id);
}

async function retirePluginBatch(ids: readonly string[], admissionId?: string, absent: readonly string[] = [], signal?: AbortSignal): Promise<{ retired: string[]; failure?: string }> {
  signal?.throwIfAborted();
  if (admissionId !== undefined && (typeof admissionId !== "string" || !/^[a-f0-9]{32}$/u.test(admissionId))) throw new Error("plugin-unload.invalid-admission");
  const selected = [...ids, ...absent];
  if (!selected.length || selected.length > 4096 || new Set(selected).size !== selected.length || selected.some(id => typeof id !== "string" || !id || id.length > 256)) throw new Error("plugin-unload.invalid-selection");
  const independent = activeReload?.allowsIndependentRetirement === true && admissionId === undefined && selected.length === 1;
  if (closed || closing || failed || retirementInProgress || mountingPlugins || onDemandRequests || suppressedInstalls.busy() ||
      (independent ? selected.some(id => retiringPlugins.has(id)) : retiringPlugins.size > 0 || activeReload !== undefined)) throw new Error("plugin-unload.lifecycle-busy");
  const pending = new Set(onDemandActivator?.statuses().filter(status => status.phase === "loading" || status.phase === "resolving").map(status => status.pluginId));
  for (const id of ids) {
    if (pending.has(id)) throw new Error(`plugin-unload.installing: ${id}`);
    if (!typedMediaPlugins.has(id) && (admissionId !== undefined || !dynamicExtensionModules.has(id))) throw new Error(`plugin-unload.unavailable: ${id}`);
    const storeOwner = admissionId === undefined ? dynamicExtensionModules.get(id) : undefined;
    if (storeOwner) requireIdleStoreOwner(id, storeOwner);
  }
  if (admissionId === undefined) {
    retirementInProgress = true;
    for (const id of selected) retiringPlugins.add(id);
    try {
      const retired = retirePluginSelection(ids, absent, {
        owner: id => {
          const mounted = typedMediaPlugins.get(id), dynamic = dynamicExtensionModules.get(id), deferred = onDemandModules.get(id);
          if (mounted && dynamic && mounted !== dynamic || deferred && (mounted ?? dynamic) !== deferred) throw new Error(`plugin-unload.owner-changed: ${id}`);
          return mounted ?? dynamic ?? deferred;
        },
        known: id => dynamicExtensionRecords.has(id) || admittedPluginModules.has(id) || !!explicitPluginModules?.some(row => row.pluginId === id) || !!workerCatalog?.moduleUrl(id) || !!workerCatalog?.extensionModuleUrl(id),
        pending: id => pending.has(id),
        check: (id, owner) => {
          if (!wgpuPluginReadyV1(owner) || wgpuPluginHasActiveWorkV1(owner)) throw new Error(`plugin-unload.owner-active: ${id}`);
        },
        reserve: detachedPluginRetirements.reserve,
        publish: owners => { publishWgpuPluginBatchV1([], owners); },
        withdraw: (id, owner) => {
          if (typedMediaPlugins.get(id) === owner) typedMediaPlugins.delete(id);
          if (dynamicExtensionModules.get(id) === owner) dynamicExtensionModules.delete(id);
          if (onDemandModules.get(id) === owner) onDemandModules.delete(id);
        },
        suppress: (id, owner) => recordPluginRetirement(id, owner && hubPluginOwnerAuthority.get(owner)),
      });
      return { retired };
    } catch (error) {
      return { retired: [], failure: error instanceof Error ? error.message : String(error) };
    } finally {
      for (const id of selected) retiringPlugins.delete(id);
      retirementInProgress = false;
    }
  }
  const currentScopedOwners = () => {
    const current = new Map(typedMediaPlugins);
    for (const [id, owner] of [...dynamicExtensionModules, ...onDemandModules]) {
      const existing = current.get(id);
      if (existing && existing !== owner) throw new Error(`plugin-unload.owner-changed: ${id}`);
      current.set(id, owner);
    }
    return current;
  };
  const initialOwners = currentScopedOwners();
  const owners = new Map(selected.map(id => [id, initialOwners.get(id)]));
  retirementInProgress = true;
  for (const id of selected) retiringPlugins.add(id);
  const release = new AbortController();
  const grantSignal = AbortSignal.any([bootAbort.signal, release.signal, ...(signal ? [signal] : []), AbortSignal.timeout(PLUGIN_RELOAD_STEP_DEADLINE_MILLISECONDS)]);
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    grantSignal.throwIfAborted();
    const answer = JSON.parse(await requestHostIo(JSON.stringify({op:"plugin-generation-scoped-grant",pluginIds:selected,admissionId}),null,grantSignal,true));
    if (typeof answer?.token !== "string" || !/^[a-f0-9]{32}$/u.test(answer.token) || typeof answer.authorityId !== "string" || !/^[a-f0-9]{32}$/u.test(answer.authorityId) || !Number.isSafeInteger(answer.expiresAt)) throw new Error("plugin-unload.invalid-grant");
    grantSignal.throwIfAborted();
    if (Date.now() >= answer.expiresAt) throw new Error("plugin-unload.grant-expired");
    if (!Array.isArray(answer.graph) || answer.graph.length > 128 || answer.graph.some((row: any) => !row || typeof row.pluginId !== "string" || !/^[a-z0-9][a-z0-9._-]{0,127}$/u.test(row.pluginId) || !Array.isArray(row.dependencies) || row.dependencies.length > 128 || new Set(row.dependencies).size !== row.dependencies.length || row.dependencies.some((id: unknown) => typeof id !== "string" || !/^[a-z0-9][a-z0-9._-]{0,127}$/u.test(id))) || new Set(answer.graph.map((row: any) => row.pluginId)).size !== answer.graph.length || selected.some(id => !answer.graph.some((row: any) => row.pluginId === id))) throw new Error("plugin-unload.invalid-grant-graph");
    const graphIds = new Set<string>(answer.graph.map((row: {pluginId:string}) => row.pluginId));
    if (answer.graph.some((row: {dependencies:string[]}) => row.dependencies.some(id => !graphIds.has(id)))) throw new Error("plugin-unload.invalid-grant-graph");
    timer = setTimeout(() => release.abort(), answer.expiresAt - Date.now());
    const current = currentScopedOwners();
    for (const id of selected) if (current.get(id) !== owners.get(id)) throw new Error("plugin-unload.owner-changed: " + id);
    const retained = selected.filter(id => {
      const owner = current.get(id);
      if (!owner) return ids.includes(id);
      return absent.includes(id) || hubPluginOwnerAuthority.get(owner) !== answer.authorityId || !wgpuPluginReadyV1(owner) || wgpuPluginHasActiveWorkV1(owner);
    });
    const graph = new Map<string, readonly string[]>(answer.graph.map((row: {pluginId:string;dependencies:string[]}) => [row.pluginId, row.dependencies]));
    for (const [id, owner] of current) graph.set(id, requiredDependencies(owner.manifest).map(edge => edge.pluginId));
    const safe = new Set(planScopedRetirementSelection(selected, retained, [...graph], [...current.keys()].filter(id => !selected.includes(id))));
    const safeIds = ids.filter(id => safe.has(id)), safeAbsent = absent.filter(id => safe.has(id));
    const refused = selected.filter(id => !safe.has(id));
    if (!safeIds.length && !safeAbsent.length) return { retired: [], failure: "plugin-unload.retained: " + refused.join(", ") };
    grantSignal.throwIfAborted();
    if (Date.now() >= answer.expiresAt) throw new Error("plugin-unload.grant-expired");
    const retired = retirePluginSelection(safeIds, safeAbsent, {
      owner: id => {
        const owner = current.get(id);
        if (safeAbsent.includes(id)) return owner;
        if (!owner || owner !== owners.get(id) || hubPluginOwnerAuthority.get(owner) !== answer.authorityId) throw new Error("plugin-unload.owner-changed: " + id);
        return owner;
      },
      known: () => true,
      pending: id => onDemandActivator?.statuses().some(status => status.pluginId === id && (status.phase === "loading" || status.phase === "resolving")) ?? false,
      check: (id, owner) => { if (!wgpuPluginReadyV1(owner) || wgpuPluginHasActiveWorkV1(owner)) throw new Error("plugin-unload.owner-active: " + id); },
      reserve: () => { const reservation = detachedPluginRetirements.reserve(); return { release: () => reservation.release(), retire: dispose => reservation.retire(dispose, { defer: true }) }; },
      publish: mounted => {
        grantSignal.throwIfAborted();
        if (Date.now() >= answer.expiresAt) throw new Error("plugin-unload.grant-expired");
        publishWgpuPluginBatchV1([], mounted);
      },
      withdraw: (id, owner) => { if (typedMediaPlugins.get(id) === owner) typedMediaPlugins.delete(id); if (onDemandModules.get(id) === owner) onDemandModules.delete(id); },
      suppress: id => recordPluginRetirement(id, answer.authorityId),
    });
    return refused.length ? { retired, failure: "plugin-unload.retained: " + refused.join(", ") } : { retired };
  } catch (error) {
    return { retired: [], failure: error instanceof Error ? error.message : String(error) };
  } finally {
    if (timer !== undefined) clearTimeout(timer);
    release.abort();
    for (const id of selected) retiringPlugins.delete(id);
    retirementInProgress = false;
  }
}

(globalThis as { semioWgpuRetirePlugin?: (pluginId: string) => Promise<void> }).semioWgpuRetirePlugin = async pluginId => {
  const result = await retirePluginBatch([pluginId]);
  if (result.failure !== undefined) throw new Error(result.failure);
};

(globalThis as { semioWgpuRetirePluginGroup?: (idsJson: string, admissionId?: string, expectedAbsentJson?: string, signal?: AbortSignal) => Promise<string> }).semioWgpuRetirePluginGroup = async (idsJson, admissionId, expectedAbsentJson, signal) => {
  const ids = JSON.parse(idsJson) as unknown;
  const absent = expectedAbsentJson === undefined ? [] : JSON.parse(expectedAbsentJson) as unknown;
  if (!Array.isArray(ids) || !Array.isArray(absent)) throw new Error("plugin-unload.invalid-selection");
  const { retired, failure } = await retirePluginBatch(ids, admissionId, absent, signal);
  return JSON.stringify([retired, failure ?? null]);
};

(globalThis as { semioWgpuWakePluginReload?: () => void }).semioWgpuWakePluginReload = () => frameTurns?.requestRuntimeWake();
const PLUGIN_RELOAD_STEP_DEADLINE_MILLISECONDS = 30_000;

(globalThis as { semioWgpuPluginReloadProgress?: (operation: string) => readonly [number, number] | undefined }).semioWgpuPluginReloadProgress =
  operation => activeReload?.operation === operation ? activeReload?.progress : undefined;


(globalThis as { semioWgpuCanDiscoverHubPlugins?: () => boolean }).semioWgpuCanDiscoverHubPlugins = () => hubPluginDiscoveryAvailable;

(globalThis as { semioWgpuCanReloadPluginGroup?: () => boolean }).semioWgpuCanReloadPluginGroup = () =>
  workerCatalog !== undefined || !!explicitPluginModules?.length || admittedPluginModules.size > 0 || hubPluginGenerationAvailable || dynamicExtensionRecords.size > 0;

(globalThis as { semioWgpuExtensionStoreConfigured?: () => boolean }).semioWgpuExtensionStoreConfigured = () => browserExtensionStoreConfigured;

async function preparePluginReload(operation: string, idsJson: string, residentJson: string, admissionId?: string, removalJson?: string, partialGroup = false) {
  const storeDelta = removalJson !== undefined;
  try {
  if (admissionId !== undefined && !hubPluginGenerationAvailable) throw new Error("plugin-reload.generation-unavailable");
  if (!operation || operation.length > 256 || activeReload || closed || closing || failed || retiringPlugins.size || mountingPlugins || onDemandRequests || suppressedInstalls.busy()) throw new Error("plugin-reload.lifecycle-busy");
  const ids = JSON.parse(idsJson) as unknown;
  if (!Array.isArray(ids) || (!ids.length && !storeDelta) || ids.length > 4096 || ids.some(id => typeof id !== "string" || !id || id.length > 256) || new Set(ids).size !== ids.length) {
    throw new Error("plugin-reload.invalid-selection");
  }
  const resident = JSON.parse(residentJson) as unknown;
  if (!Array.isArray(resident) || resident.length > 4096 || resident.some(id => typeof id !== "string" || !id || id.length > 256) || new Set(resident).size !== resident.length) throw new Error("plugin-reload.invalid-residents");
  const removals: unknown = storeDelta ? JSON.parse(removalJson!) : [];
  if (!Array.isArray(removals) || ids.length + removals.length === 0 || ids.length + removals.length > 4096 || removals.some(id => typeof id !== "string" || !id || id.length > 256 || ids.includes(id)) || new Set(removals).size !== removals.length) throw new Error("plugin-reload.invalid-selection");
  const abort = new AbortController();
  const signal = AbortSignal.any([bootAbort.signal, abort.signal]);
  const active: ActivePluginReload = { operation, abort, storeDelta, allowsIndependentRetirement: true };
  activeReload = active;
  const selected = new Set<string>(ids);
  const reserved = new Set<string>();
  const currentOwners = () => new Map([...typedMediaPlugins, ...dynamicExtensionModules]);
  const capturedOwners = currentOwners();
  const capturedRecords = new Map(dynamicExtensionRecords);
  const capturedStoreRevision = extensionStoreRevision;
  let stagedStoreObservation: symbol | undefined;
  const localModuleUrl = (id: string) => admittedPluginModules.get(id)?.moduleUrl ?? explicitPluginModules?.find(row => row.pluginId === id)?.moduleUrl ?? workerCatalog?.moduleUrl(id) ?? workerCatalog?.extensionModuleUrl(id);
  const capturedLocalUrls = new Map<string, string>();
  const replacementModules = new Map<string, WgpuAdmittedPluginModule>();
  let onAbort: (() => void) | undefined;
  const lease = await stagePluginReplacements(ids, {
    bindCancellation: cancel => { active.cancel = cancel; },
    admit: id => {
      if (storeDelta) {
        if (!capturedRecords.has(id) || manualPluginSuppression.contains(id)) throw new Error(`extension-store.unavailable: ${id}`);
      } else if (admissionId === undefined) manualPluginSuppression.requireSelected(id, selected);
      if (admissionId !== undefined && capturedRecords.has(id)) throw new Error(`plugin-reload.store-conflict: ${id}`);
    },
    protect: owners => reservePluginReloadOwners(owners, reserved, retiringPlugins, capturedOwners, currentOwners(),
      handle => requiredDependencies(handle.manifest).map(dependency => dependency.pluginId)),
    deadline: () => AbortSignal.timeout(PLUGIN_RELOAD_STEP_DEADLINE_MILLISECONDS),
    progress: (complete, total) => {
      active.progress = [complete, total];
      frameTurns?.requestRuntimeWake();
    },
    prepare: (id, candidateSignal) => {
      return monitoredSuspension(`plugin-reload:${id}`, async () => {
      const record = admissionId === undefined ? capturedRecords.get(id) : undefined;
      if (record) {
        const prepared = await preparePluginModule(id, record.moduleUrl, candidateSignal, undefined, consumedTopics(id), record.extends, () => frameTurns?.requestRuntimeWake());
        if (prepared.handle.manifest.pluginId !== id || prepared.handle.manifest.version !== record.version) {
          await prepared.dispose();
          throw new Error(`plugin-reload.store-identity: ${id}`);
        }
        return { ...prepared, generationId: record.packageHash, generationSource: "store" as const, bridge: pluginHandleForBridge(prepared.handle), dependencies: requiredDependencies(prepared.handle.manifest).map(edge => edge.pluginId) };
      }
      if (admissionId === undefined && !hubPluginGenerationAvailable) {
        const moduleUrl = localModuleUrl(id);
        if (!moduleUrl) throw new Error(`plugin-reload.local-unavailable: ${id}`);
        capturedLocalUrls.set(id, moduleUrl);
        const descriptor = await fetchPackageDescriptor(id, moduleUrl, componentPackageReceiptSource, candidateSignal);
        const admitted = admittedWgpuPluginModule(moduleUrl, descriptor);
        await provePluginComponents(getShardClient(), descriptor, moduleUrl, candidateSignal);
        const prepared = await preparePluginModule(id, moduleUrl, candidateSignal, descriptor, consumedTopics(id), undefined, () => frameTurns?.requestRuntimeWake());
        replacementModules.set(id, admitted);
        return { ...prepared, generationId: moduleUrl, generationSource: "local" as const, bridge: pluginHandleForBridge(prepared.handle), dependencies: admitted.dependencies.filter(edge => edge.activation !== "on-demand").map(edge => edge.pluginId) };
      }
      const generation = await acquireHubPluginGeneration(id, candidateSignal, admissionId);
      if (!generation) throw new Error(`plugin-reload.generation-unavailable: ${id}`);
      const { moduleUrl } = generation;
      if (generation.authorityId && manualPluginSuppression.suppressedFromHub(generation.authorityId, id) && !selected.has(id)) throw new Error(`plugin-install.suppressed-prerequisite: ${id}`);
      const descriptor = await fetchPackageDescriptor(id, moduleUrl, componentPackageReceiptSource, candidateSignal);
      const admitted = admittedWgpuPluginModule(moduleUrl, descriptor, generation.authorityId);
      await provePluginComponents(getShardClient(), descriptor, moduleUrl, candidateSignal);
      const prepared = await preparePluginModule(id, moduleUrl, candidateSignal, descriptor, consumedTopics(id), undefined, () => frameTurns?.requestRuntimeWake());
      replacementModules.set(id, admitted);
      return { ...prepared, generationId: generation.generationId, generationSource: "hub" as const, bridge: pluginHandleForBridge(prepared.handle), dependencies: admitted.dependencies.filter(edge => edge.activation !== "on-demand").map(edge => edge.pluginId) };
    }, suspensionLedger);
    },
    publishBatch: (ordered, withdrawn) => {
      if (stagedStoreObservation !== undefined) {
        if (extensionStoreRevision !== capturedStoreRevision) throw new Error("plugin-reload.store-roster-changed");
        if (extensionStoreObservation === stagedStoreObservation) throw new Error("plugin-reload.store-roster-unverified");
      }
      for (const id of reserved) {
        const owner = capturedOwners.get(id);
        if (currentOwners().get(id) !== owner || dynamicExtensionRecords.get(id) !== capturedRecords.get(id) || capturedLocalUrls.has(id) && capturedLocalUrls.get(id) !== localModuleUrl(id) || owner && !wgpuPluginReadyV1(owner)) throw new Error(`plugin-reload.owner-changed: ${id}`);
      }
      for (const { id, replacement } of ordered) {
        const owner = capturedOwners.get(id);
        if (replacement.generationSource === "store") requireIdleStoreOwner(id, owner);
        else if (owner && wgpuPluginHasActiveWorkV1(owner)) throw new Error(`plugin-reload.owner-active: ${id}`);
      }
      const removed = withdrawn.map(id => {
        const owner = capturedOwners.get(id);
        if (!owner || dynamicExtensionModules.get(id) !== owner || capturedRecords.has(id)) throw new Error(`extension-store.owner-changed: ${id}`);
        requireIdleStoreOwner(id, owner);
        return owner;
      });
      return publishWgpuPluginBatchV1(ordered.map(({id,replacement}) => ({candidate: replacement, predecessor: capturedOwners.get(id)})), removed);
    },
    replace: (id, handle) => {
      let previous: typeof handle | undefined;
      if (capturedRecords.has(id) && admissionId === undefined) {
        previous = dynamicExtensionModules.get(id);
        dynamicExtensionModules.set(id, handle);
      } else {
        admittedPluginModules.set(id, replacementModules.get(id)!);
        const authority = replacementModules.get(id)?.hubAuthority;
        if (authority) hubPluginOwnerAuthority.set(handle, authority);
        previous = replacePluginOwner(id, handle, typedMediaPlugins, onDemandModules, onDemandActivator);
      }
      if (!storeDelta && selected.has(id)) {
        const authority = replacementModules.get(id)?.hubAuthority;
        if (authority) manualPluginSuppression.committedFromHub(authority, id);
        else manualPluginSuppression.committed(id, true);
      }
      return previous;
    },
    remove: id => { const previous = dynamicExtensionModules.get(id); dynamicExtensionModules.delete(id); return previous; },
    dispose: handle => handle.dispose(),
    reserveRetirement: detachedPluginRetirements.reserve,
    release: () => {
      if (onAbort) signal.removeEventListener("abort", onAbort);
      for (const id of reserved) retiringPlugins.delete(id);
      if (activeReload === active) activeReload = undefined;
    },
    report: error => console.error("WGPU plugin replacement disposal failed", error),
  }, signal, new Set(resident), storeDelta ? { removals, allowPartial: true, allowFailures: true } : partialGroup ? { removals: [], allowPartial: true, allowFailures: true, allowFailure: (id, error) => error instanceof Error && (/^(plugin-install\.suppressed-prerequisite|plugin-reload\.(?:local-unavailable|generation-unavailable))(?::|$)/u.test(error.message) || capturedRecords.has(id) && (error.message === `plugin-reload.store-identity: ${id}` || error.message === `plugin.descriptor-identity-mismatch: ${id}`)) } : undefined);
  if (storeDelta || lease.sources.includes("store")) stagedStoreObservation = extensionStoreObservation;
  if (admissionId !== undefined && lease.ids.length) {
    try {
      const checkSignal = AbortSignal.any([signal, AbortSignal.timeout(PLUGIN_RELOAD_STEP_DEADLINE_MILLISECONDS)]);
      const answer = JSON.parse(await requestHostIo(JSON.stringify({op:"plugin-generation-scoped-check",pluginId:lease.ids[0],admissionId}), null, checkSignal));
      if (answer?.available !== true) throw new Error("plugin-reload.scope-withdrawn");
    } catch (error) { lease.cancel(); throw error; }
  }
  onAbort = lease.cancel;
  signal.addEventListener("abort", onAbort, { once: true });
  if (signal.aborted) {
    lease.cancel();
    signal.throwIfAborted();
  }
  return {...lease,operationSignal:signal,hubAuthorities: new Map([...replacementModules].map(([id, module]) => [id, module.hubAuthority]))};
  } finally { frameTurns?.requestRuntimeWake(); }
}

(globalThis as { semioWgpuPrepareStoreDelta?: (operation: string, idsJson: string, residentJson: string, removalJson: string) => Promise<unknown> }).semioWgpuPrepareStoreDelta = (operation, ids, resident, removals) => preparePluginReload(operation, ids, resident, undefined, removals);

(globalThis as { semioWgpuPreparePluginGroup?: (operation:string,ids:string,resident:string) => Promise<unknown> }).semioWgpuPreparePluginGroup = (operation,ids,resident) => preparePluginReload(operation,ids,resident,undefined,undefined,true);

(globalThis as { semioWgpuPreparePluginReload?: (operation: string, idsJson: string, residentJson: string) => Promise<unknown> }).semioWgpuPreparePluginReload = (operation,ids,resident) => preparePluginReload(operation,ids,resident);
(globalThis as { semioWgpuDiscoverHubPlugins?: (operation:string) => Promise<string> }).semioWgpuDiscoverHubPlugins = async operation => {
  if(!operation||operation.length>256||activeReload||closed||closing||failed)throw new Error("plugin-reload.lifecycle-busy");
  const abort=new AbortController();activeReload={operation,abort};
  try{return await requestHostIo(JSON.stringify({op:"plugin-generation-scoped-discover"}),null,AbortSignal.any([bootAbort.signal,abort.signal,AbortSignal.timeout(30000)]));}
  finally{if(activeReload?.abort===abort)activeReload=undefined;}
};
async function prepareScopedPluginReload(operation:string,ids:string,resident:string,admissionId:string,partialGroup:boolean) {
  if(!/^[a-f0-9]{32}$/u.test(admissionId))throw new Error("plugin-reload.invalid-admission");
  const lease=await preparePluginReload(operation,ids,resident,admissionId,undefined,partialGroup),local=new AbortController(),signal=AbortSignal.any([bootAbort.signal,local.signal,lease.operationSignal]);let started=false,finished=false,token:string|undefined,grantedId:string|undefined,grantedOrder:readonly string[]|undefined,expiresAt=0,timer:ReturnType<typeof setTimeout>|undefined;
  const release=()=>{if(timer!==undefined)clearTimeout(timer);timer=undefined;token=undefined;local.abort();};
  const cancel=()=>{if(finished)return;finished=true;local.abort();lease.cancel();release();};
  signal.addEventListener("abort",cancel,{once:true});
  const grant=async(order?:readonly string[])=>{
    if(started||finished)throw new Error("plugin-reload.replacement-settled");started=true;
    try{signal.throwIfAborted();
      const member = partialGroup ? order?.[0] : lease.ids[0];
      if (!member || partialGroup && (!order?.length || new Set(order).size !== order.length || order.some(id => !lease.ids.includes(id)))) throw new Error("plugin-reload.invalid-grant-selection");
      grantedId = member;
      grantedOrder = [...(partialGroup ? order! : lease.ids)];
      const grantSignal = AbortSignal.any([signal, AbortSignal.timeout(PLUGIN_RELOAD_STEP_DEADLINE_MILLISECONDS)]);
      const answer = JSON.parse(await requestHostIo(JSON.stringify({op:"plugin-generation-scoped-grant",pluginIds:grantedOrder,admissionId}), null, grantSignal, true));
      if(typeof answer?.token!=="string"||!/^[a-f0-9]{32}$/u.test(answer.token)||typeof answer.authorityId!=="string"||!/^[a-f0-9]{32}$/u.test(answer.authorityId)||!Number.isSafeInteger(answer.expiresAt))throw new Error("plugin-reload.invalid-grant");
      if(grantedOrder.some(id => lease.hubAuthorities.get(id) !== answer.authorityId))throw new Error("plugin-reload.authority-changed");token=answer.token;expiresAt=answer.expiresAt;
      signal.throwIfAborted();if(Date.now()>=expiresAt)throw new Error("plugin-reload.grant-expired");timer=setTimeout(cancel,Math.max(0,expiresAt-Date.now()));
    }catch(error){cancel();throw error;}
  };
  const commit=(order:readonly string[])=>{
    if(finished||!token)throw new Error("plugin-reload.grant-unavailable");
    try{signal.throwIfAborted();if(Date.now()>=expiresAt)throw new Error("plugin-reload.grant-expired");if(!grantedId || !grantedOrder || order.length !== grantedOrder.length || new Set(order).size !== order.length || order.some((id,index) => partialGroup ? id !== grantedOrder![index] : !grantedOrder!.includes(id)))throw new Error("plugin-reload.invalid-grant-selection");lease.commit(order);finished=true;signal.removeEventListener("abort",cancel);release();}
    catch(error){cancel();throw error;}
  };
  return {ids:lease.ids,generations:lease.generations,sources:lease.sources,bridges:lease.bridges,failures:lease.failures,admissionId,cancel,grant,commit};
}
(globalThis as { semioWgpuPrepareScopedPluginReload?: (operation:string,ids:string,resident:string,admissionId:string) => Promise<unknown> }).semioWgpuPrepareScopedPluginReload = (operation,ids,resident,admissionId) => prepareScopedPluginReload(operation,ids,resident,admissionId,false);
(globalThis as { semioWgpuPrepareScopedPluginGroup?: (operation:string,ids:string,resident:string,admissionId:string) => Promise<unknown> }).semioWgpuPrepareScopedPluginGroup = (operation,ids,resident,admissionId) => prepareScopedPluginReload(operation,ids,resident,admissionId,true);

(globalThis as { semioWgpuCancelPluginInstall?: (pluginId: string) => boolean }).semioWgpuCancelPluginInstall = pluginId => {
  if (lazyPluginInstalls.cancel(pluginId)) return true;
  if (!suppressedInstalls.has(pluginId)) return false;
  return suppressedInstalls.withdraw(pluginId);
};

(globalThis as { semioWgpuCancelStoreDelta?: (operation: string) => boolean }).semioWgpuCancelStoreDelta = operation => {
  if (activeReload?.operation !== operation || !activeReload.storeDelta) return false;
  const active = activeReload;
  active.abort.abort();
  active.cancel?.();
  return true;
};

(globalThis as { semioWgpuCancelPluginReload?: (operation: string) => boolean }).semioWgpuCancelPluginReload = operation => {
  if (activeReload?.operation !== operation) return false;
  const active = activeReload;
  active.abort.abort();
  active.cancel?.();
  return true;
};

/** ⏳️ The doors the shell and a host call to activate a deferred plugin by node kind, tag, event or id (`🧬️schema/🧩️plugin-modules/🔣️.json` `$defs.onDemandRequest`): the answer is the outcome JSON and never a rejection for a missing optional plugin; `semioWgpuCancelOnDemand` withdraws one plugin or, without an id, every activation in flight. */
(globalThis as { semioWgpuActivateOnDemand?: (requestJson: string) => Promise<string> }).semioWgpuActivateOnDemand = async (requestJson) => {
  if (retiringPlugins.size) throw new Error("on-demand.retiring: plugin retirement is in progress");
  onDemandRequests++;
  try { return JSON.stringify(await (onDemandActivator?.request(admitOnDemandRequest(JSON.parse(requestJson) as unknown)) ?? { requested: [], active: [], unavailable: [], cancelled: [] })); }
  finally { onDemandRequests--; }
};

(globalThis as { semioWgpuOnDemandStatuses?: (locale: string) => string }).semioWgpuOnDemandStatuses = (locale) =>
  JSON.stringify((onDemandActivator?.statuses() ?? []).map((status) => ({ ...status, label: onDemandStatusLabel(status, locale), announcement: onDemandStatusAnnouncement(status) })));

/** 🔎️ The deferred plugins one request would start, as a JSON array of plugin ids (ascending, none for an unknown request or an already active owner). The wgpu shell installs each through {@link lazyPluginInstalls}, which routes through the activator, so the shell's install band shows the progress and its cancel stops the load. */
(globalThis as { semioWgpuResolveOnDemand?: (requestJson: string) => string }).semioWgpuResolveOnDemand = (requestJson) =>
  JSON.stringify((onDemandActivator?.owners(admitOnDemandRequest(JSON.parse(requestJson) as unknown)) ?? []).filter(id => !selectedSourceSuppressed(id, selectedModuleSource(id, false))));

(globalThis as { semioWgpuCancelOnDemand?: (pluginId?: string) => number }).semioWgpuCancelOnDemand = (pluginId) => onDemandActivator?.cancel(pluginId) ?? 0;

const dynamicExtensionModules = new Map<string, Awaited<ReturnType<typeof loadPluginModule>>>();
const requireIdleStoreOwner = (id: string, owner: Awaited<ReturnType<typeof loadPluginModule>> | undefined) => {
  if (owner && wgpuPluginHasActiveWorkV1(owner)) throw new Error(`extension-store.owner-active: ${id}`);
};
(globalThis as { semioWgpuActiveStoreOwners?: () => string }).semioWgpuActiveStoreOwners = () =>
  JSON.stringify([...dynamicExtensionModules].filter(([, owner]) => wgpuPluginHasActiveWorkV1(owner)).map(([id]) => id).sort());

const dynamicExtensionRecords = new Map<string, WgpuDynamicExtensionRecord>();
let extensionStoreId: string | undefined;
let extensionStoreRevision = -1;
let extensionStoreObservation = Symbol();

(globalThis as { semioWgpuSyncExtensionRecords?: (json: string) => boolean }).semioWgpuSyncExtensionRecords = json => {
  const { storeId, revision, extensions } = parseWgpuExtensionStoreRoster(JSON.parse(json));
  if (extensionStoreId !== undefined && extensionStoreId !== storeId) throw new Error("extension-store.authority-changed");
  if (revision < extensionStoreRevision) return false;
  const next = new Map<string, WgpuDynamicExtensionRecord>();
  for (const record of extensions) {
    const previous = dynamicExtensionRecords.get(record.extensionId);
    next.set(record.extensionId, previous && JSON.stringify(previous) === JSON.stringify(record) ? previous : record);
  }
  if (revision === extensionStoreRevision) {
    if (next.size !== dynamicExtensionRecords.size || [...next].some(([id, record]) => dynamicExtensionRecords.get(id) !== record)) throw new Error("extension-store.revision-conflict");
    extensionStoreObservation = Symbol();
    return true;
  }
  extensionStoreId = storeId;
  extensionStoreRevision = revision;
  extensionStoreObservation = Symbol();
  dynamicExtensionRecords.clear();
  for (const [id, record] of next) dynamicExtensionRecords.set(id, record);
  return true;
};
(globalThis as { semioWgpuPluginSuppressed?: (id: string) => boolean }).semioWgpuPluginSuppressed = id => manualPluginSuppression.contains(id);

installWgpuDynamicExtensionDoor(globalThis, async (record, operationSignal) => {
  if (closed || closing || failed) throw new Error("extension-install.closing: the frame Worker is closing");
  const id = record.extensionId;
  const previous = dynamicExtensionModules.get(id);
  const revision = extensionStoreRevision;
  const signal = AbortSignal.any([bootAbort.signal, operationSignal]);
  const retirement = detachedPluginRetirements.reserve();
  const candidate = await monitoredSuspension(`extension-install:${id}`, () => preparePluginModule(id, record.moduleUrl, signal, undefined, consumedTopics(id), record.extends, () => frameTurns?.requestRuntimeWake()), suspensionLedger).catch(error => {
    retirement.release();
    throw error;
  });
  return {
    handle: pluginHandleForBridge(candidate.handle), manifest: candidate.handle.manifest,
    publish() {
      if (closed || closing || failed || retiringPlugins.has(id) || dynamicExtensionModules.get(id) !== previous) throw new Error(`extension-install.owner-changed: ${id}`);
      if (extensionStoreRevision !== revision && JSON.stringify(dynamicExtensionRecords.get(id)) !== JSON.stringify(record)) throw new Error(`extension-install.roster-changed: ${id}`);
      requireIdleStoreOwner(id, previous);
      publishWgpuPluginBatchV1([{candidate, predecessor: previous}]);
      dynamicExtensionModules.set(id, candidate.handle);
      manualPluginSuppression.committed(id, true);
      if (previous) retirement.retire(() => previous.dispose());
      else retirement.release();
    },
    async dispose() {
      try {
        await candidate.dispose();
        retirement.release();
      } catch (error) {
        retirement.retire(() => candidate.dispose());
        throw error;
      }
    },
  };
}, async (extensionId) => {
  const module = dynamicExtensionModules.get(extensionId);
  if (!module) return;
  requireIdleStoreOwner(extensionId, module);
  await module.dispose();
  if (dynamicExtensionModules.get(extensionId) === module) dynamicExtensionModules.delete(extensionId);
});
