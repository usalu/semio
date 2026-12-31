import { createNaturalSourceRuntimeV1 } from "../../../../🧱️elements/🔌️PluginRuntime/📚️natural-source/🚪️runtime/🟦️.ts";
import { createWgpuNaturalSenderV1 } from "../📥️natural-action-lane/📤️sender.ts";
import { hasWgpuNaturalFileActionV1 } from "../📥️natural-action-lane/📜️capability.ts";
import { yieldWgpuUi } from "../🍽️ui-intake-and-route/🟦️.ts";
import { stashOperationPublication, type WgpuPluginHandle } from "../🧾️typed-operations-and-handle/🟦️.ts";
import { registerWgpuGuestBlobOwner } from "../🫙️guest-blobs/🟦️.ts";
import { createWgpuLinkedReadsV1 } from "../🔗️linked-read/🟦️.ts";
import { contributionManifests, loadedWgpuHandles } from "../🎛️contributions-and-effects/🟦️.ts";
import { captureManifestPublicationBatchV1, createManifestPublication, type ManifestPublicationV1 } from "../../../../🧱️elements/🔌️PluginRuntime/🧩️module-loader/manifest-publication.ts";
import { acquirePluginDescriptor, createInstanceBookkeeping } from "./🪪️descriptor-and-instance-state/🟦️.ts";
import { createRenderSurface, createTurnDrivers } from "./🖼️render-and-turn-drivers/🟦️.ts";
import { createExtensionCompletion, createRequestActor } from "./📞️extension-and-request-actors/🟦️.ts";
import { createContributionsAndBackbone } from "./🧲️contributions-and-backbone/🟦️.ts";
import { buildPluginHandle } from "./🔌️plugin-handle/🟦️.ts";
import { allocateWgpuRequestActorId } from "./🔌️plugin-handle/🧰️module-instance-ids/🟦️.ts";

export type PreparedWgpuPluginModuleV1 = { readonly handle: WgpuPluginHandle; publish(): WgpuPluginHandle; dispose(): Promise<void> };
type WgpuPreparedOwnerV1 = { publication: ManifestPublicationV1; requirePrepared(): void; admit(): void; hasActiveWork(): boolean };
const wgpuPreparedOwners = new WeakMap<WgpuPluginHandle, WgpuPreparedOwnerV1>();

/** 🚦️ Reports whether this exact worker owner can still admit new work. */
export function wgpuPluginReadyV1(handle: WgpuPluginHandle): boolean {
  return loadedWgpuHandles.get(handle.pluginId) === handle && wgpuPreparedOwners.get(handle)?.publication.published() === true;
}

/** 🧰️ Reports live instance or invocation ownership before an installed extension can be replaced. */
export function wgpuPluginHasActiveWorkV1(handle: WgpuPluginHandle): boolean {
  return wgpuPreparedOwners.get(handle)?.hasActiveWork() === true;
}

/** 🧷️ Validates every candidate and exact predecessor before publishing the group in one activation transaction. */
export function publishWgpuPluginBatchV1(rows: readonly { candidate: PreparedWgpuPluginModuleV1; predecessor: WgpuPluginHandle | undefined }[], removals: readonly WgpuPluginHandle[] = []): readonly WgpuPluginHandle[] {
  const handles = rows.map(row => row.candidate.handle);
  const owners = handles.map(handle => {
    const owner = wgpuPreparedOwners.get(handle);
    if (!owner) throw new Error("plugin-publication.unknown-owner");
    owner.requirePrepared();
    return owner;
  });
  const predecessors = rows.map(({ predecessor }) => {
    if (!predecessor) return undefined;
    const owner = wgpuPreparedOwners.get(predecessor);
    if (!owner || loadedWgpuHandles.get(predecessor.pluginId) !== predecessor) throw new Error("plugin-publication.unknown-predecessor");
    return owner.publication;
  });
  const withdrawals = removals.map(handle => {
    const owner = wgpuPreparedOwners.get(handle);
    if (!owner || loadedWgpuHandles.get(handle.pluginId) !== handle) throw new Error("plugin-publication.unknown-predecessor");
    return owner.publication;
  });
  captureManifestPublicationBatchV1(owners.map(owner => owner.publication), predecessors, withdrawals).publish();
  for (const owner of owners) owner.admit();
  return handles;
}

/** 🐚️ Admits a descriptor and prepares a handle before publishing its runtime registrations.
 * The published handle activates worker actors on demand and owns their retirement. */
export async function preparePluginModule(pluginId: string, moduleUrl: string, signal: AbortSignal | undefined, admittedDescriptor: import("@semio-tech/framework").PluginPackageDescriptor | undefined, consumedTopicsFor: (appId: string) => readonly string[], host?: string, requestRuntimeWake?: () => void): Promise<PreparedWgpuPluginModuleV1> {
  const { registry, manifest, packageId, componentSha256, shardClient, entry } = await acquirePluginDescriptor({ signal, admittedDescriptor, pluginId, moduleUrl, host });
  const publication = createManifestPublication(registry, entry);
  const { requireActorId, requireUiRoute, executeFor, uiRouteByInstance, state, closingInstances, actorIdByInstance, channelRequests, requireChannel, lifecycleByInstance, channelByInstance, openingInstances, retiringInstances, releaseInstance, codecActorId } = createInstanceBookkeeping({ pluginId });
  const { drainSpawnedJobs, turnOutcomes, drainTypedOperations, channelHandle, deliverTimer, adoptHostDocumentEffect, takeAttributedDocumentEffect, acknowledgeHostDocumentOutcome, notifyHostDocumentProgress, retireHostDocumentEffects, naturalLanes } = createTurnDrivers({ requireUiRoute, executeFor, state, closingInstances, actorIdByInstance, requireActorId, pluginId, requestRuntimeWake });
  const { renderSurface } = createRenderSurface({ requireActorId, requireUiRoute, executeFor, uiRouteByInstance, drainTypedOperations });
  const { captureExtensionCompletion, emptyInvocation } = createExtensionCompletion({ requireActorId, requireUiRoute, executeFor, drainSpawnedJobs, turnOutcomes, drainTypedOperations });
  const linkedReads = createWgpuLinkedReadsV1(pluginId, {
    capture: captureExtensionCompletion,
    publish: (instanceId, response) => {
      if (!response.requestedEffects?.length) return;
      stashOperationPublication(instanceId, { completed: false, requestedEffects: [...response.requestedEffects] });
      requestRuntimeWake?.();
    },
    report: (instanceId, error) => console.error("wgpu-bridge linked read failed", pluginId, instanceId, error),
  });
  const blobOwner = {
    instanceOf: (actorId) => [...actorIdByInstance].find(([instanceId, held]) => held === actorId && !closingInstances.has(instanceId))?.[0],
    complete: async (instanceId, req, outcome) => {
      const response = await captureExtensionCompletion(instanceId, req).complete(outcome);
      if (!response.requestedEffects?.length) return;
      stashOperationPublication(instanceId, { completed: false, requestedEffects: [...response.requestedEffects] });
      requestRuntimeWake?.();
    },
    report: (instanceId, error) => console.error(`wgpu-bridge guest blob for instance ${instanceId} of ${pluginId} failed`, error),
  } satisfies Parameters<typeof registerWgpuGuestBlobOwner>[1];
  const { invoke, dispatchInvokeExtension, retireRequestActor, retireInvocations } = createRequestActor({ state, pluginId, requestActorId: allocateWgpuRequestActorId(pluginId), registry, captureExtensionCompletion });
  const { pushScopedContributions, documentBackbone, receiveDocumentBackbone } = createContributionsAndBackbone({ pluginId, consumedTopicsFor, emptyInvocation, channelRequests, requireChannel, manifest, requireActorId, requireUiRoute, executeFor, drainSpawnedJobs, turnOutcomes });
  const naturalSender = hasWgpuNaturalFileActionV1(manifest) ? createWgpuNaturalSenderV1(naturalLanes, createNaturalSourceRuntimeV1, yieldWgpuUi, () => performance.now()) : undefined;
  const { handle } = buildPluginHandle({ pluginId, manifest, packageId, componentSha256, state, actorIdByInstance, closingInstances, registry, shardClient, lifecycleByInstance, executeFor, uiRouteByInstance, channelHandle, channelRequests, channelByInstance, openingInstances, retiringInstances, releaseInstance, requireChannel, renderSurface, requireActorId, deliverTimer, captureExtensionCompletion, invoke, dispatchInvokeExtension, pushScopedContributions, documentBackbone, receiveDocumentBackbone, codecActorId, retireRequestActor, retireInvocations, turnOutcomes, adoptHostDocumentEffect, takeAttributedDocumentEffect, acknowledgeHostDocumentOutcome, notifyHostDocumentProgress, retireHostDocumentEffects, naturalLanes, naturalSender, linkedReads });
  let retireBlobOwner: (() => void) | undefined;
  let admitted = false;
  let disposed = false;
  let activeInvocations = 0;
  const published: WgpuPluginHandle = {
    ...handle,
    ...(handle.sendNaturalSourceAction ? { sendNaturalSourceAction: (...args: Parameters<NonNullable<WgpuPluginHandle["sendNaturalSourceAction"]>>) =>
      wgpuPluginReadyV1(published) ? handle.sendNaturalSourceAction!(...args).finally(() => requestRuntimeWake?.()) : Promise.reject(new Error("plugin-publication.unavailable")) } : {}),
    createApp: (...args) => wgpuPluginReadyV1(published) ? handle.createApp(...args).finally(() => requestRuntimeWake?.()) : Promise.reject(new Error("plugin-publication.unavailable")),
    destroyApp: (...args) => handle.destroyApp(...args).finally(() => requestRuntimeWake?.()),
    invoke: async (...args) => {
      if (!wgpuPluginReadyV1(published)) throw new Error("plugin-publication.unavailable");
      activeInvocations++;
      try { return await handle.invoke(...args); }
      finally {
        activeInvocations--;
        requestRuntimeWake?.();
      }
    },
    dispose: async () => {
      disposed = true;
      linkedReads.dispose();
      publication.beginDispose();
      await handle.dispose();
      retireBlobOwner?.();
      publication.release();
      if (loadedWgpuHandles.get(pluginId) === published) {
        loadedWgpuHandles.delete(pluginId);
        contributionManifests.delete(pluginId);
      }
    },
  };
  const owner = {
    publication,
    hasActiveWork() {
      return !state.disposing && (activeInvocations > 0 || actorIdByInstance.size > 0 || closingInstances.size > 0);
    },
    requirePrepared() {
      if (admitted || disposed) throw new Error(`plugin-publication.invalid: ${pluginId}`);
      signal?.throwIfAborted();
    },
    admit() {
      retireBlobOwner = registerWgpuGuestBlobOwner(pluginId, blobOwner);
      loadedWgpuHandles.set(pluginId, published);
      contributionManifests.set(pluginId, manifest);
      admitted = true;
    },
  };
  wgpuPreparedOwners.set(published, owner);
  return {
    handle: published,
    publish() {
      owner.requirePrepared();
      captureManifestPublicationBatchV1([publication], [undefined]).publish();
      owner.admit();
      return published;
    },
    dispose: () => published.dispose(),
  };
}

/** 📦️ Prepares and publishes one plugin for normal loading. */
export async function loadPluginModule(pluginId: string, moduleUrl: string, signal: AbortSignal | undefined, admittedDescriptor: import("@semio-tech/framework").PluginPackageDescriptor | undefined, consumedTopicsFor: (appId: string) => readonly string[], host?: string, requestRuntimeWake?: () => void): Promise<WgpuPluginHandle> {
  const prepared = await preparePluginModule(pluginId, moduleUrl, signal, admittedDescriptor, consumedTopicsFor, host, requestRuntimeWake);
  try { return prepared.publish(); } catch (error) { await prepared.dispose(); throw error; }
}
