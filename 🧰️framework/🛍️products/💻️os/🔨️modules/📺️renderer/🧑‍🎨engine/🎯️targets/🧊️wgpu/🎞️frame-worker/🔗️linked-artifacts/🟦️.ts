/** 🔗️ The worker's local catalog and program actors supply linked artifact snapshots. */
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES, encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import type { LocalCatalog } from "@semio-tech/framework/config/mutations";
import { createLinkedArtifactSourceV1, type LinkedPluginV1, type LinkedProgramHandleV1 } from "../../../../🧱️elements/🏛️ShellHost/🔗️linked-artifact-source/🟦️.ts";
import { registerLinkedArtifactSource } from "../../../../🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/linked-read-effect.ts";
import { guestBlobStore } from "../../../../🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/guest-blob-effect.ts";
import { wgpuLinkedProgramsV1 } from "../../🐚️plugin-bridge/🔗️linked-read/🟦️.ts";
import { typedMediaPlugins, onDemandActivator } from "../🧵️state/🟦️.ts";
import { requestHostIo } from "../📦️assets-and-host-io/🟦️.ts";

let releaseSource: (() => void) | undefined;

/** 🪝️ Projects a wgpu actor handle onto the shared local linked-artifact source. */
export function installWgpuLinkedArtifacts(): () => void {
  releaseSource?.();
  const lifetime = new AbortController();
  const source = createLinkedArtifactSourceV1({
    openPrograms: wgpuLinkedProgramsV1,
    plugin: (pluginId) => {
      const handle = typedMediaPlugins.get(pluginId);
      if (!handle) return undefined;
      const projected: LinkedProgramHandleV1 = {
        createApp: handle.createApp,
        destroyApp: handle.destroyApp,
        loadAppDocumentArchive: (instance, archive, signal) => handle.loadAppDocumentArchive(instance, encodeDocumentArchiveBytes(archive), signal),
        readAppDocumentIdentity: async (instance) => {
          const identity = await handle.readAppDocumentIdentity(instance);
          return { app_instance_id: identity.appInstanceId, parent_document_id: identity.parentDocumentId, base_revision: BigInt(identity.baseRevision) };
        },
        submitMediaExport: handle.submitMediaExport,
        pollMediaExport: handle.pollMediaExport,
        takeMediaExportChunk: handle.takeMediaExportChunk,
        cancelMediaExport: handle.cancelMediaExport,
      };
      return { handle: projected, apps: handle.manifest.apps as unknown as LinkedPluginV1["apps"] };
    },
    loadPlugin: async (pluginId, signal) => {
      if (!onDemandActivator) throw new Error("link-read.target-unavailable");
      await onDemandActivator.request({ kind: "plugin", pluginId }, signal);
      signal.throwIfAborted();
      if (!typedMediaPlugins.has(pluginId)) throw new Error("link-read.target-unavailable");
    },
    keptDocument: async (documentId, signal) => {
      const catalog = JSON.parse(await requestHostIo(JSON.stringify({ op: "local-catalog-read" }), null, signal)) as LocalCatalog;
      if (!catalog || !Array.isArray(catalog.documents)) throw new Error("link-read.invalid-catalog");
      return catalog.documents.find(document => document.documentId === documentId);
    },
    readKept: async (document, signal) => {
      if (document.storage !== "folder") return null;
      const answer = JSON.parse(await requestHostIo(JSON.stringify({ op: "backbone-folder", verb: "read", uri: `folder://${document.target}`, documentId: document.documentId }), null, signal)) as { status?: number; bodyBase64?: string; error?: string };
      if (answer.error) throw new Error(answer.error);
      if (answer.status === 204) return null;
      if (answer.status !== 200 || typeof answer.bodyBase64 !== "string") throw new Error("link-read.target-unavailable");
      if (answer.bodyBase64.length > Math.ceil(DOCUMENT_ARCHIVE_MAXIMUM_BYTES / 3) * 4) throw new Error("link-read.capacity");
      return Uint8Array.from(atob(answer.bodyBase64), character => character.charCodeAt(0));
    },
    drain: async () => {},
    blob: (hash) => guestBlobStore().get(hash),
  });
  const unregister = registerLinkedArtifactSource({ read: (link, signal) => source.read(link, AbortSignal.any([signal, lifetime.signal])) });
  releaseSource = () => { lifetime.abort(); unregister(); };
  return releaseSource;
}

/** 🧹️ Retires the worker's catalog source when its lifecycle closes. */
export function retireWgpuLinkedArtifacts(): void {
  releaseSource?.();
  releaseSource = undefined;
}
