import type { AppDefinition } from "@semio-tech/framework";
import { decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import type { BrowserMediaKeepProgressV1, PresentedMediaSlot } from "../../../../🎬️media/🌐️browser/🟦️.ts";
import { declaredMediaFileExportV1, downloadDeclaredMediaFileV1 } from "../../../../🎬️media/📤️file/🟦️.ts";
import { naturalFileMediaInputV1 } from "../../../../🧱️elements/🛠️ShellHelpers/🎞️media-import/🟦️.ts";
import { matchesGeneratedMediaImportV1 } from "../../../../🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/📄️natural-file-format.ts";
import { boundedLocalArtifactTextV1, localArtifactAdmissionV1 } from "../../../../🧱️elements/🏛️ShellHost/🗂️local-catalog/📥️artifact/🟦️.ts";
import { sharedBrowserFolderV1 } from "../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts";
import { createBlobPageAccumulator } from "../../../../../../🏪️store/📦️blob/📄️pages/🟦️.ts";
import type { WgpuPluginHandle } from "../../🐚️plugin-bridge/🧾️typed-operations-and-handle/🟦️.ts";

type HostRequest = (request: string, bytes: Uint8Array | null, signal: AbortSignal) => Promise<string>;

/** 🎧️ Keeps a checked selected output in a fresh browser-folder artifact. */
export function createWgpuPlaybackKeepV1(plugins: Map<string, WgpuPluginHandle>, host: HostRequest) {
  let dataDir: string | null = null;
  let editorManifests: ReadonlyMap<string, WgpuPluginHandle["manifest"]> = new Map();
  let activator: { available(pluginId: string): boolean; activate(pluginId: string, signal: AbortSignal): Promise<void> } | undefined;
  const resolve = (slot: PresentedMediaSlot) => {
    const producer = plugins.get(slot.pluginId);
    const sources = producer?.manifest.apps.filter(app => app.controllerId === slot.controllerId) ?? [];
    if (!producer || sources.length !== 1 || !slot.props.resource || !dataDir) return null;
    const declaration = declaredMediaFileExportV1(sources[0] as unknown as AppDefinition, "keepPlaybackArtifact");
    if (!declaration || declaration.outputPort !== slot.props.resource.outputPort || declaration.mediaType !== slot.props.mediaType) return null;
    const manifests = new Map(editorManifests);
    for (const [pluginId, handle] of plugins) manifests.set(pluginId, handle.manifest);
    const editors = [...manifests].flatMap(([pluginId, manifest]) => manifest.apps.flatMap(app => {
      const io = app.io;
      if (typeof io !== "object" || io === null || !("artifactSchema" in io) || !boundedLocalArtifactTextV1(io.artifactSchema)) return [];
      return matchesGeneratedMediaImportV1(app as unknown as AppDefinition, declaration) ? [{ pluginId, handle: plugins.get(pluginId), app, schema: io.artifactSchema }] : [];
    }));
    const editor = editors.length === 1 ? editors[0]! : undefined;
    return editor && (editor.handle || activator?.available(editor.pluginId)) ? { producer, declaration, editor, dataDir } : null;
  };
  return {
    setEditorCatalog: (manifests: ReadonlyMap<string, WgpuPluginHandle["manifest"]>, activation: { available(pluginId: string): boolean; activate(pluginId: string, signal: AbortSignal): Promise<void> }) => { editorManifests = manifests; activator = activation; },
    refresh: async (signal: AbortSignal) => {
      const answer: unknown = JSON.parse(await host(JSON.stringify({ op: "local-catalog-generated-folder" }), null, signal));
      dataDir = typeof indexedDB !== "undefined" && typeof navigator !== "undefined" && !!navigator.locks && typeof answer === "string" && (answer === "/@browser" || answer.startsWith("/@browser/")) ? answer : null;
      return dataDir !== null;
    },
    available: (slot: PresentedMediaSlot) => resolve(slot) !== null,
    keep: async (slot: PresentedMediaSlot, signal: AbortSignal, current: () => boolean, progress?: BrowserMediaKeepProgressV1) => {
      const selected = resolve(slot), resource = slot.props.resource;
      if (!selected || !resource) throw new Error("browser-media.keep-unavailable");
      const { producer, declaration } = selected;
      if (!selected.editor.handle) {
        if (!activator?.available(selected.editor.pluginId)) throw new Error("browser-media.keep-editor-unavailable");
        progress?.("activate", 0, null);
        await activator.activate(selected.editor.pluginId, signal);
        signal.throwIfAborted();
      }
      const live = resolve(slot);
      if (!current() || !live?.editor.handle || live.producer !== producer || live.dataDir !== selected.dataDir || live.declaration.outputPort !== declaration.outputPort || live.declaration.filename !== declaration.filename || live.declaration.mediaType !== declaration.mediaType || live.declaration.formatKind !== declaration.formatKind || live.editor.pluginId !== selected.editor.pluginId || live.editor.app.id !== selected.editor.app.id || live.editor.schema !== selected.editor.schema) throw new Error("browser-media.keep-editor-changed");
      const editor = { ...live.editor, handle: live.editor.handle };
      const held = () => current() && dataDir === selected.dataDir && plugins.get(slot.pluginId) === producer && plugins.get(editor.pluginId) === editor.handle;
      const verify = async () => {
        signal.throwIfAborted();
        if (!held()) throw new Error("media-export.source-changed");
        const identity = await producer.readAppDocumentIdentity(slot.appInstanceId);
        signal.throwIfAborted();
        if (!held() || identity.appInstanceId !== slot.appInstanceId || identity.parentDocumentId !== resource.parentDocumentId || identity.baseRevision !== resource.revision) throw new Error("media-export.source-changed");
      };
      const input = naturalFileMediaInputV1(declaration.formatKind), pages = createBlobPageAccumulator();
      const captured: { blob?: Blob; size: number } = { size: 0 };
      const port = { ...producer, readAppDocumentIdentity: async (id: number) => {
        const identity = await producer.readAppDocumentIdentity(id);
        return { app_instance_id: identity.appInstanceId, parent_document_id: identity.parentDocumentId, base_revision: BigInt(identity.baseRevision) };
      } };
      progress?.("export", 0, null);
      const exported = await downloadDeclaredMediaFileV1({ instanceId: slot.appInstanceId, declaration, port, signal, current: held, progress: (completed, total) => progress?.("export", completed, total), selection: { ...resource, windowId: slot.windowId }, sinkFactory: async () => ({ write: async chunk => { captured.size += chunk.byteLength; if (captured.size > input.maximumBytes) throw new Error("browser-media.keep-too-large"); pages.write(chunk); }, abort: async () => pages.discard(), close: async () => { captured.blob = pages.finish(declaration.mediaType); } }) });
      const blob = captured.blob;
      signal.throwIfAborted();
      if (!exported || !blob) throw new Error("browser-media.keep-export-failed");
      if (blob.size > input.maximumBytes) throw new Error("browser-media.keep-too-large");
      const bytes = new Uint8Array(await blob.arrayBuffer());
      await verify();
      const instance = await editor.handle.createApp(editor.app.id);
      try {
        signal.throwIfAborted();
        progress?.("import", 0, null);
        await editor.handle.importAppMedia(instance, input.port, input.descriptor, bytes);
        progress?.("import", 1, 1);
        await verify();
        const identity = await editor.handle.readAppDocumentIdentity(instance);
        if (!identity.parentDocumentId || identity.parentDocumentId === resource.parentDocumentId || identity.appInstanceId !== instance) throw new Error("browser-media.keep-destination-identity");
        const verifyBoth = async () => {
          await verify();
          const latest = await editor.handle.readAppDocumentIdentity(instance);
          await verify();
          if (latest.appInstanceId !== instance || latest.parentDocumentId !== identity.parentDocumentId || latest.baseRevision !== identity.baseRevision) throw new Error("browser-media.keep-destination-changed");
        };
        progress?.("archive", 0, null);
        const archive = await editor.handle.readAppDocumentArchive(instance, signal, (completed, total) => progress?.("archive", completed, total));
        const references = await editor.handle.inspectPortableArchive(editor.app.id, archive, signal, (completed, total) => progress?.("archive", completed, total));
        if (references.length) throw new Error("browser-media.keep-external-references");
        await verifyBoth();
        const admission = await localArtifactAdmissionV1({ documentId: identity.parentDocumentId, schema: editor.schema, name: declaration.filename, surface: { pluginId: editor.handle.pluginId, appId: editor.app.id }, archive: decodeDocumentArchiveBytes(archive) }, selected.dataDir, Date.now());
        if ("refusal" in admission) throw new Error("browser-media.keep-admission-refused");
        const receipt = await sharedBrowserFolderV1().admitFresh(admission.binding.path, identity.parentDocumentId, admission.archive, signal, verifyBoth, JSON.stringify(admission.document));
        if (!receipt?.head.generation) throw new Error("browser-media.keep-admission-unavailable");
        progress?.("catalog", 0, null);
        try {
          const result = JSON.parse(await host(JSON.stringify({ op: "local-catalog-publish-generated", documentId: identity.parentDocumentId, generation: receipt.head.generation }), null, AbortSignal.timeout(30000)));
          if (result !== true) throw new Error("catalog acknowledgment unavailable");
          progress?.("catalog", 1, 1);
        } catch (cause) { throw new Error("browser-media.keep-publication-pending", { cause }); }
      } finally {
        await editor.handle.destroyApp(instance).catch((error: unknown) => console.warn("[wgpu-worker] generated artifact editor retirement failed", error));
      }
    },
  };
}
