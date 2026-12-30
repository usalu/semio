import { stashOperationPublication, type WgpuPluginHandle } from "../🧾️typed-operations-and-handle/🟦️.ts";
import { registerWgpuGuestBlobOwner } from "../🫙️guest-blobs/🟦️.ts";
import { contributionManifests, loadedWgpuHandles } from "../🎛️contributions-and-effects/🟦️.ts";
import { acquirePluginDescriptor, createInstanceBookkeeping } from "./🪪️descriptor-and-instance-state/🟦️.ts";
import { createRenderSurface, createTurnDrivers } from "./🖼️render-and-turn-drivers/🟦️.ts";
import { createExtensionCompletion, createRequestActor } from "./📞️extension-and-request-actors/🟦️.ts";
import { createContributionsAndBackbone } from "./🧲️contributions-and-backbone/🟦️.ts";
import { buildPluginHandle } from "./🔌️plugin-handle/🟦️.ts";
import { allocateWgpuRequestActorId } from "./🔌️plugin-handle/🧰️module-instance-ids/🟦️.ts";
import { createWgpuLinkedReadsV1 } from "../🔗️linked-read/🟦️.ts";

/** 🐚️ Admits a descriptor and prepares a handle before publishing its runtime registrations.
 * The published handle activates worker actors on demand and owns their retirement. */
export async function preparePluginModule(pluginId: string, moduleUrl: string, signal: AbortSignal | undefined, admittedDescriptor: import("@semio-tech/framework").PluginPackageDescriptor | undefined, consumedTopicsFor: (appId: string) => readonly string[], host?: string, requestRuntimeWake?: () => void): Promise<{ readonly handle: WgpuPluginHandle; publish(): WgpuPluginHandle; dispose(): Promise<void> }> {
  const { registry, manifest, packageId, componentSha256, shardClient, publish: publishDescriptor } = await acquirePluginDescriptor({ signal, admittedDescriptor, pluginId, moduleUrl, host });
  const { requireActorId, requireUiRoute, executeFor, uiRouteByInstance, state, closingInstances, actorIdByInstance, channelRequests, requireChannel, lifecycleByInstance, channelByInstance, openingInstances, retiringInstances, releaseInstance, codecActorId } = createInstanceBookkeeping({ pluginId });
  const { drainSpawnedJobs, turnOutcomes, drainTypedOperations, channelHandle, deliverTimer, adoptHostDocumentEffect, takeAttributedDocumentEffect, acknowledgeHostDocumentOutcome, notifyHostDocumentProgress, retireHostDocumentEffects } = createTurnDrivers({ requireUiRoute, executeFor, state, closingInstances, actorIdByInstance, requireActorId, pluginId, requestRuntimeWake });
  const { renderSurface } = createRenderSurface({ requireActorId, requireUiRoute, executeFor, uiRouteByInstance, drainTypedOperations });
  const { captureExtensionCompletion, emptyInvocation } = createExtensionCompletion({ requireActorId, requireUiRoute, executeFor, drainSpawnedJobs, turnOutcomes, drainTypedOperations });
  const linkedReads = createWgpuLinkedReadsV1(pluginId, {
    capture: captureExtensionCompletion,
    publish: (instanceId, response) => {
      if (!response.requestedEffects?.length) return;
      stashOperationPublication(instanceId, { completed: false, requestedEffects: [...response.requestedEffects] });
      requestRuntimeWake?.();
    },
    report: (instanceId, error) => console.error(`wgpu-bridge linked read for instance ${instanceId} of ${pluginId} failed`, error),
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
  const { invoke, dispatchInvokeExtension, retireRequestActor } = createRequestActor({ state, pluginId, requestActorId: allocateWgpuRequestActorId(pluginId), registry, captureExtensionCompletion });
  const { pushScopedContributions, documentBackbone, receiveDocumentBackbone } = createContributionsAndBackbone({ pluginId, consumedTopicsFor, emptyInvocation, channelRequests, requireChannel, manifest, requireActorId, requireUiRoute, executeFor, drainSpawnedJobs, turnOutcomes });
  const { handle } = buildPluginHandle({ pluginId, manifest, packageId, componentSha256, state, actorIdByInstance, closingInstances, registry, shardClient, lifecycleByInstance, executeFor, uiRouteByInstance, channelHandle, channelRequests, channelByInstance, openingInstances, retiringInstances, releaseInstance, requireChannel, renderSurface, requireActorId, deliverTimer, captureExtensionCompletion, invoke, dispatchInvokeExtension, pushScopedContributions, documentBackbone, receiveDocumentBackbone, codecActorId, retireRequestActor, turnOutcomes, adoptHostDocumentEffect, takeAttributedDocumentEffect, acknowledgeHostDocumentOutcome, notifyHostDocumentProgress, retireHostDocumentEffects, linkedReads });
  let retireBlobOwner: (() => void) | undefined;
  let retireDescriptor: (() => void) | undefined;
  let admitted = false;
  let disposed = false;
  const published: WgpuPluginHandle = {
    ...handle,
    createApp: (...args) => admitted && !disposed ? handle.createApp(...args) : Promise.reject(new Error("plugin-publication.unavailable")),
    invoke: (...args) => admitted && !disposed ? handle.invoke(...args) : Promise.reject(new Error("plugin-publication.unavailable")),
    dispose: async () => {
      disposed = true;
      linkedReads.dispose();
      await handle.dispose();
      retireBlobOwner?.();
      retireDescriptor?.();
      if (loadedWgpuHandles.get(pluginId) === published) {
        loadedWgpuHandles.delete(pluginId);
        contributionManifests.delete(pluginId);
      }
    },
  };
  return {
    handle: published,
    publish: () => {
      if (admitted || disposed) throw new Error(`plugin-publication.invalid: ${pluginId}`);
      signal?.throwIfAborted();
      retireDescriptor = publishDescriptor();
      retireBlobOwner = registerWgpuGuestBlobOwner(pluginId, blobOwner);
      loadedWgpuHandles.set(pluginId, published);
      admitted = true;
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
