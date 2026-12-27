import { versionSatisfies } from "@semio-tech/framework-kernel/plugin-graph";
import { SuppressedPluginInstalls, prepareWithRequiredOwners } from "./manual-suppression.ts";
import { admittedPluginModules, bootAbort, closed, closing, consumedTopics, diagnosticsStamp, explicitPluginModules, failed, frameTurns, hubPluginGenerationAvailable, hubPluginDiscoveryAvailable, manualPluginSuppression, onDemandActivator, onDemandModules, scope, suspensionLedger, typedMediaPlugins, workerCatalog } from "./🧵️state/🟦️.ts";
import type { BrowserFrameUiMessage } from "../🚚️browser-frame-transport/📋️contract/🟦️.ts";
import { receive } from "./📨️receive/🟦️.ts";
import { requestFault } from "./🧯️close-and-fault/🟦️.ts";
import { declareBootSubphase, monitoredSuspension } from "./⏱️steps-and-reporting/🟦️.ts";
import { acquireHubPluginGeneration, requestHostIo } from "./📦️assets-and-host-io/🟦️.ts";
import { rasterizeIconSvgPreview } from "./🖼️icon-svg-preview/🟦️.ts";
import { createLazyPluginInstallDoor, publishLazyPrepared, retirePluginOwner, replacePluginOwner } from "./🧩️lazy-install/🟦️.ts";
import { loadPluginModule, preparePluginModule } from "../🐚️plugin-bridge/🔌️plugin-module-loader/🟦️.ts";
import { provePluginComponents } from "../🐚️plugin-bridge/🔌️plugin-module-loader/reload-proof.ts";
import { getShardClient } from "../🐚️plugin-bridge/🧵️shard-and-actor-calls/🟦️.ts";
import { pluginHandleForBridge } from "../🐚️plugin-bridge/🟦️.ts";
import { admitOnDemandRequest, fetchPackageDescriptor, requiredDependencies, onDemandStatusAnnouncement, onDemandStatusLabel } from "@semio-tech/framework";
import { componentPackageReceiptSource } from "@semio-tech/framework-plugin/receipt";
import { installWgpuDynamicExtensionDoor } from "../🧩️dynamic-extension/🟦️.ts";
import { admittedWgpuPluginModule, type WgpuAdmittedPluginModule } from "../🧩️plugin-modules/🟦️.ts";
import { stagePluginReplacements } from "./plugin-reload.ts";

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
let activeReload: { operation: string; abort: AbortController } | undefined;
let onDemandRequests = 0;
let mountingPlugins = 0;
const suppressedInstalls = new SuppressedPluginInstalls<Awaited<ReturnType<typeof loadPluginModule>>>(error => console.error("suppressed plugin disposal failed", error));
const lazyPluginInstalls = createLazyPluginInstallDoor({
  moduleUrl: (pluginId) => admittedPluginModules.get(pluginId)?.moduleUrl ?? explicitPluginModules?.find(row => row.pluginId === pluginId)?.moduleUrl ?? workerCatalog?.moduleUrl(pluginId) ?? workerCatalog?.extensionModuleUrl(pluginId),
  mount: async (pluginId, moduleUrl, operationSignal, explicit) => {
    if (!manualPluginSuppression.allows(pluginId, explicit)) throw new Error(`plugin-install.suppressed: ${pluginId}`);
    if (retiringPlugins.has(pluginId)) throw new Error(`plugin-install.retiring: ${pluginId}`);
    mountingPlugins++;
    try {
      if (closed || closing || failed) throw new Error("plugin-install.closing: the frame Worker is closing");
      if (manualPluginSuppression.contains(pluginId)) {
        const signal = AbortSignal.any([bootAbort.signal, operationSignal]);
        return await suppressedInstalls.stage(
          pluginId,
          prepareWithRequiredOwners(
            monitoredSuspension(`plugin-install:${pluginId}`, () => preparePluginModule(pluginId, moduleUrl, signal, undefined, consumedTopics(pluginId), undefined, () => frameTurns?.requestRuntimeWake()), suspensionLedger),
            signal, owner => requiredDependencies(owner.manifest),
            async (dependency, ownerSignal) => {
              if (manualPluginSuppression.contains(dependency.pluginId)) throw new Error(`plugin-install.suppressed-prerequisite: ${dependency.pluginId}`);
              let resident = typedMediaPlugins.get(dependency.pluginId);
              if (!resident) {
                await onDemandActivator?.request({ kind: "plugin", pluginId: dependency.pluginId }, ownerSignal);
                ownerSignal.throwIfAborted();
                resident = typedMediaPlugins.get(dependency.pluginId);
              }
              if (!resident || dependency.version !== undefined && !versionSatisfies(resident.manifest.version, dependency.version)) throw new Error(`plugin-install.prerequisite-unavailable: ${dependency.pluginId}`);
            },
          ),
          signal, pluginHandleForBridge,
          module => {
            const deferred = onDemandActivator?.markAdmitted(pluginId) ?? false;
            typedMediaPlugins.set(pluginId, module);
            if (deferred) onDemandModules.set(pluginId, module);
            manualPluginSuppression.committed(pluginId, true);
          },
        );
      }
      if (!onDemandModules.has(pluginId) && !manualPluginSuppression.contains(pluginId)) {
        const outcome = await onDemandActivator?.request({ kind: "plugin", pluginId }, operationSignal);
        if (outcome !== undefined && outcome.requested.length > 0 && !outcome.active.includes(pluginId)) throw new Error(`plugin-install.unavailable: ${pluginId}`);
      }
      operationSignal.throwIfAborted();
      const existing = onDemandModules.get(pluginId);
      if (existing) {
        const handle = pluginHandleForBridge(existing);
        typedMediaPlugins.set(pluginId, existing);
        manualPluginSuppression.committed(pluginId, explicit);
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
          manualPluginSuppression.committed(pluginId, explicit);
          return handle;
        },
        () => { if (!manualPluginSuppression.allows(pluginId, explicit)) throw new Error(`plugin-install.suppressed: ${pluginId}`); },
      );
    } finally { mountingPlugins--; }
  },
  progress: (pluginId, phase) => {
    if (diagnosticsStamp === true) console.debug(`[TRACE] wgpu lazy plugin install ${pluginId} ${phase}`);
  },
});

(globalThis as { semioWgpuInstallPlugin?: (pluginId: string, explicit: boolean) => Promise<unknown> }).semioWgpuInstallPlugin = (pluginId, explicit) => retiringPlugins.size ? Promise.reject(new Error("plugin-install.retiring: plugin retirement is in progress")) : suppressedInstalls.has(pluginId) ? Promise.reject(new Error(`plugin-install.pending: ${pluginId}`)) : !manualPluginSuppression.allows(pluginId, explicit === true) ? Promise.reject(new Error(`plugin-install.suppressed: ${pluginId}`)) : lazyPluginInstalls.install(pluginId, explicit === true);

(globalThis as { semioWgpuSettlePluginInstall?: (pluginId: string, bridge: unknown, accept: boolean) => boolean }).semioWgpuSettlePluginInstall = (pluginId, bridge, accept) =>
  suppressedInstalls.owns(bridge) ? suppressedInstalls.settle(pluginId, bridge, accept) : !accept || !manualPluginSuppression.contains(pluginId);

async function retirePluginBatch(ids: readonly string[]): Promise<{ retired: string[]; failure?: string }> {
  if (!ids.length || ids.length > 4096 || new Set(ids).size !== ids.length || ids.some(id => typeof id !== "string" || !id || id.length > 256)) throw new Error("plugin-unload.invalid-selection");
  if (closed || closing || failed || retiringPlugins.size || activeReload || mountingPlugins || onDemandRequests || suppressedInstalls.busy()) throw new Error("plugin-unload.lifecycle-busy");
  const pending = new Set(onDemandActivator?.statuses().filter(status => status.phase === "loading" || status.phase === "resolving").map(status => status.pluginId));
  for (const id of ids) {
    if (pending.has(id)) throw new Error(`plugin-unload.installing: ${id}`);
    if (!typedMediaPlugins.has(id)) throw new Error(`plugin-unload.unavailable: ${id}`);
  }

  for (const id of ids) retiringPlugins.add(id);
  const retired: string[] = [];
  try {
    for (const id of ids) {
      await retirePluginOwner(id, typedMediaPlugins, onDemandModules);
      retired.push(id);
      manualPluginSuppression.retired(id);
      if (onDemandActivator && !onDemandActivator.invalidate(id)) throw new Error(`plugin-unload.installing: ${id}`);
    }
    return { retired };
  } catch (error) {
    return { retired, failure: error instanceof Error ? error.message : String(error) };
  } finally {
    for (const id of ids) retiringPlugins.delete(id);
  }
}

(globalThis as { semioWgpuRetirePlugin?: (pluginId: string) => Promise<void> }).semioWgpuRetirePlugin = async pluginId => {
  const result = await retirePluginBatch([pluginId]);
  if (result.failure !== undefined) throw new Error(result.failure);
};

(globalThis as { semioWgpuRetirePluginGroup?: (idsJson: string) => Promise<string> }).semioWgpuRetirePluginGroup = async idsJson => {
  const ids = JSON.parse(idsJson) as unknown;
  if (!Array.isArray(ids)) throw new Error("plugin-unload.invalid-selection");
  const { retired, failure } = await retirePluginBatch(ids);
  return JSON.stringify([retired, failure ?? null]);
};

(globalThis as { semioWgpuWakePluginReload?: () => void }).semioWgpuWakePluginReload = () => frameTurns?.requestRuntimeWake();

(globalThis as { semioWgpuCanDiscoverHubPlugins?: () => boolean }).semioWgpuCanDiscoverHubPlugins = () => hubPluginDiscoveryAvailable;

(globalThis as { semioWgpuCanReloadPluginGroup?: () => boolean }).semioWgpuCanReloadPluginGroup = () => hubPluginGenerationAvailable;

async function preparePluginReload(operation: string, idsJson: string, residentJson: string, expectedGeneration?: string) {
  try {
  if (!hubPluginGenerationAvailable) throw new Error("plugin-reload.generation-unavailable");
  if (closed || closing || failed || retiringPlugins.size || mountingPlugins || onDemandRequests || suppressedInstalls.busy()) throw new Error("plugin-reload.lifecycle-busy");
  const ids = JSON.parse(idsJson) as unknown;
  if (!Array.isArray(ids) || !ids.length || ids.length > 4096 || ids.some(id => typeof id !== "string" || !id || id.length > 256) || new Set(ids).size !== ids.length) {
    throw new Error("plugin-reload.invalid-selection");
  }
  const resident = JSON.parse(residentJson) as unknown;
  if (!Array.isArray(resident) || resident.length > 4096 || resident.some(id => typeof id !== "string" || !id || id.length > 256) || new Set(resident).size !== resident.length) throw new Error("plugin-reload.invalid-residents");
  const abort = new AbortController();
  const signal = AbortSignal.any([bootAbort.signal, abort.signal, AbortSignal.timeout(30000)]);
  activeReload = { operation, abort };
  const reserved = new Set<string>(ids);
  for (const id of reserved) retiringPlugins.add(id);
  const replacementModules = new Map<string, WgpuAdmittedPluginModule>();
  let onAbort: (() => void) | undefined;
  const lease = await stagePluginReplacements(ids, {
    prepare: id => {
      reserved.add(id);
      retiringPlugins.add(id);
      return monitoredSuspension(`plugin-reload:${id}`, async () => {
      const generation = await acquireHubPluginGeneration(id, signal, expectedGeneration);
      if (!generation) throw new Error(`plugin-reload.generation-unavailable: ${id}`);
      const { moduleUrl } = generation;
      const descriptor = await fetchPackageDescriptor(id, moduleUrl, componentPackageReceiptSource, signal);
      const admitted = admittedWgpuPluginModule(moduleUrl, descriptor);
      await provePluginComponents(getShardClient(), descriptor, moduleUrl, signal);
      const prepared = await preparePluginModule(id, moduleUrl, signal, descriptor, consumedTopics(id), undefined, () => frameTurns?.requestRuntimeWake());
      replacementModules.set(id, admitted);
      return { ...prepared, generationId: generation.generationId, bridge: pluginHandleForBridge(prepared.handle), dependencies: admitted.dependencies.filter(edge => edge.activation !== "on-demand").map(edge => edge.pluginId) };
    }, suspensionLedger);
    },
    replace: (id, handle) => {
      admittedPluginModules.set(id, replacementModules.get(id)!);
      const previous = replacePluginOwner(id, handle, typedMediaPlugins, onDemandModules, onDemandActivator);
      manualPluginSuppression.committed(id, true);
      return previous;
    },
    dispose: handle => handle.dispose(),
    release: () => {
      if (onAbort) signal.removeEventListener("abort", onAbort);
      for (const id of reserved) retiringPlugins.delete(id);
      activeReload = undefined;
    },
    report: error => console.error("WGPU plugin replacement disposal failed", error),
  }, signal, new Set(resident));
  if (expectedGeneration !== undefined) {
    try {
      const answer=JSON.parse(await requestHostIo(JSON.stringify({op:"plugin-generation-scoped-check",pluginId:lease.ids[0],generationId:expectedGeneration}),null,signal));
      if (answer?.available !== true) throw new Error("plugin-reload.scope-withdrawn");
    } catch (error) { lease.cancel(); throw error; }
  }
  onAbort = lease.cancel;
  signal.addEventListener("abort", onAbort, { once: true });
  if (signal.aborted) {
    lease.cancel();
    signal.throwIfAborted();
  }
  return {...lease,operationSignal:signal};
  } finally { frameTurns?.requestRuntimeWake(); }
}

(globalThis as { semioWgpuPreparePluginReload?: (operation: string, idsJson: string, residentJson: string) => Promise<unknown> }).semioWgpuPreparePluginReload = (operation,ids,resident) => preparePluginReload(operation,ids,resident);
(globalThis as { semioWgpuDiscoverHubPlugins?: (operation:string) => Promise<string> }).semioWgpuDiscoverHubPlugins = async operation => {
  if(!operation||operation.length>256||activeReload||closed||closing||failed)throw new Error("plugin-reload.lifecycle-busy");
  const abort=new AbortController();activeReload={operation,abort};
  try{return await requestHostIo(JSON.stringify({op:"plugin-generation-scoped-discover"}),null,AbortSignal.any([bootAbort.signal,abort.signal,AbortSignal.timeout(30000)]));}
  finally{if(activeReload?.abort===abort)activeReload=undefined;}
};
(globalThis as { semioWgpuPrepareScopedPluginReload?: (operation:string,ids:string,resident:string,generation:string) => Promise<unknown> }).semioWgpuPrepareScopedPluginReload = async (operation,ids,resident,generation) => {
  if(!/^[a-f0-9]{64}$/u.test(generation))throw new Error("plugin-reload.invalid-generation");
  const lease=await preparePluginReload(operation,ids,resident,generation),local=new AbortController(),signal=AbortSignal.any([bootAbort.signal,local.signal,lease.operationSignal]);let started=false,finished=false,token:string|undefined,expiresAt=0,timer:ReturnType<typeof setTimeout>|undefined;
  const release=()=>{if(timer!==undefined)clearTimeout(timer);timer=undefined;const owned=token;token=undefined;if(owned)void requestHostIo(JSON.stringify({op:"plugin-generation-scoped-release",token:owned}),null,AbortSignal.timeout(2000)).catch(()=>{});};
  const cancel=()=>{if(finished)return;finished=true;local.abort();lease.cancel();release();};
  signal.addEventListener("abort",cancel,{once:true});
  const grant=async()=>{
    if(started||finished)throw new Error("plugin-reload.replacement-settled");started=true;
    try{signal.throwIfAborted();const answer=JSON.parse(await requestHostIo(JSON.stringify({op:"plugin-generation-scoped-grant",pluginId:lease.ids[0],generationId:generation}),null,signal));
      if(typeof answer?.token!=="string"||!/^[a-f0-9]{32}$/u.test(answer.token)||!Number.isSafeInteger(answer.expiresAt))throw new Error("plugin-reload.invalid-grant");token=answer.token;expiresAt=answer.expiresAt;
      signal.throwIfAborted();if(Date.now()>=expiresAt)throw new Error("plugin-reload.grant-expired");timer=setTimeout(cancel,Math.max(0,expiresAt-Date.now()));
    }catch(error){cancel();throw error;}
  };
  const commit=(order:readonly string[])=>{
    if(finished||!token)throw new Error("plugin-reload.grant-unavailable");
    try{signal.throwIfAborted();if(Date.now()>=expiresAt)throw new Error("plugin-reload.grant-expired");lease.commit(order);finished=true;signal.removeEventListener("abort",cancel);release();}
    catch(error){cancel();throw error;}
  };
  return {ids:lease.ids,generations:lease.generations,bridges:lease.bridges,cancel,grant,commit};
};

(globalThis as { semioWgpuCancelPluginInstall?: (pluginId: string) => boolean }).semioWgpuCancelPluginInstall = pluginId => {
  if (lazyPluginInstalls.cancel(pluginId)) return true;
  if (!suppressedInstalls.has(pluginId)) return false;
  return suppressedInstalls.withdraw(pluginId);
};

(globalThis as { semioWgpuCancelPluginReload?: (operation: string) => boolean }).semioWgpuCancelPluginReload = operation => {
  if (activeReload?.operation !== operation) return false;
  activeReload.abort.abort();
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
  JSON.stringify((onDemandActivator?.owners(admitOnDemandRequest(JSON.parse(requestJson) as unknown)) ?? []).filter(id => manualPluginSuppression.allows(id, false)));

(globalThis as { semioWgpuCancelOnDemand?: (pluginId?: string) => number }).semioWgpuCancelOnDemand = (pluginId) => onDemandActivator?.cancel(pluginId) ?? 0;

const dynamicExtensionModules = new Map<string, Awaited<ReturnType<typeof loadPluginModule>>>();

installWgpuDynamicExtensionDoor(globalThis, async (record) => {
  if (closed || closing || failed) throw new Error("extension-install.closing: the frame Worker is closing");
  const previous = dynamicExtensionModules.get(record.extensionId);
  dynamicExtensionModules.delete(record.extensionId);
  await previous?.dispose();
  const module = await monitoredSuspension(`extension-install:${record.extensionId}`, () => loadPluginModule(record.extensionId, record.moduleUrl, bootAbort.signal, undefined, consumedTopics(record.extensionId), record.extends, () => frameTurns?.requestRuntimeWake()), suspensionLedger);
  dynamicExtensionModules.set(record.extensionId, module);
  return { handle: pluginHandleForBridge(module), manifest: module.manifest };
}, async (extensionId) => {
  const module = dynamicExtensionModules.get(extensionId);
  if (!module) return;
  dynamicExtensionModules.delete(extensionId);
  await module.dispose();
});
