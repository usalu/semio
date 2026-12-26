/** 📖️ Answers the calls one live guest instance serves by itself; the React shell and the wgpu browser shell run this one body. */
import { decodeLocalInteractionCaptureJson, LOCAL_INTERACTION_CAPTURE_MAX_BYTES, localInteractionIdentityEquals, type LocalInteractionCapture } from "@semio-tech/framework/replication";
import { faultDisplayMessage, type AppChannelClient } from "@semio-tech/framework/app-channel";
import { decodePackValue } from "@semio-tech/framework/packs";
import { conflictResolutionFromU8, mergePolicyFromU8 } from "@semio-tech/framework";
import type { AppFrameValue } from "@semio-tech/framework/wire-contracts";
import { encodeChannelBase64, shellAppFault, type ShellAppFrameV1, type ShellAppCommandV1 } from "@semio-tech/framework/mcp/channel";
import type { AppDocumentIdentity, MediaExportHandle, MediaExportStatus } from "@semio-tech/framework/wire-contracts";
import { SEGMENTED_DOWNLOAD_CONTRACT } from "../../../📤️SegmentedDownload/🟦️.ts";
import mediaExportPolicy from "../../../../🎬️media/🚚️lifecycle/🧬️schema/🔣️.json" with { type: "json" };

import type { PluginWasmHandle } from "../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";

const exportOperationPolicy = mediaExportPolicy.const;
export type AgentArtifactTimingV1 = Readonly<{ now: () => number; yieldTurn: (delayMs: number) => Promise<void> }>;
export const defaultAgentTiming: AgentArtifactTimingV1 = { now: () => globalThis.performance.now(), yieldTurn: delayMs => new Promise(resolve => globalThis.setTimeout(resolve, delayMs)) };

export type AgentPluginPortsV1 = Readonly<{
  pluginId: string;
  readLocalInteraction?: (instanceId: number, signal?: AbortSignal) => Promise<LocalInteractionCapture>;
  readHistory?: (instanceId: number) => Promise<Readonly<{ cursor?: number; upserts?: readonly HistoryHeadRowV1[] }> | null>;
  readAppDocumentPack?: (instanceId: number) => Promise<Readonly<{ pack: Uint8Array; spr: Uint8Array }> | null>;
  readAppChildHeads?: PluginWasmHandle["readAppChildHeads"];
  readAppDocumentIdentity?: (instanceId: number) => Promise<AppDocumentIdentity>;
  readStoreState?: (instanceId: number, store: "config" | "draft") => Promise<Readonly<{ pack: Uint8Array; spr: Uint8Array; ops: string }>>;
  readDecodedState?: (instanceId: number, query: unknown) => Promise<unknown>;
  readSnapshotPack?: (instanceId: number, query: unknown) => Promise<Uint8Array>;
  previewReplacement?: (instanceId: number, invocation: Readonly<{ action: unknown }> | Readonly<{ command: unknown }>, viewState?: unknown) => Promise<boolean>;
  conflicts?: (instanceId: number, write?: Readonly<{ conflictId: string; resolution: number }> | Readonly<{ policy: number }>) => Promise<unknown>;
  readWindowConfigPacks?: (instanceId: number) => Promise<readonly Readonly<{ window_id: string; window_kind_id: string; envelope_pack: ArrayLike<number> }>[]>;
  submitMediaExport?: (instanceId: number, port: string, documentId: string, revision: bigint) => Promise<MediaExportHandle>;
  pollMediaExport?: (instanceId: number, handle: MediaExportHandle) => Promise<MediaExportStatus>;
  cancelMediaExport?: (instanceId: number, handle: MediaExportHandle) => Promise<void>;
  takeMediaExportChunk?: (instanceId: number, handle: MediaExportHandle) => Promise<Readonly<{ handle: MediaExportHandle; data: Uint8Array; terminal: boolean }>>;
}>;
/** 🧷️ The fields of a history row the head is read from. */
export type HistoryHeadRowV1 = Readonly<{ seq: number; editId?: string; applied?: boolean }>;

/** 📌️ The artifact's head, stamped as `headEditId`: the edit id of the newest applied edit row, empty when none is applied. Rust twin `history_head_edit_id`. */
export function historyHeadEditIdV1(rows: readonly HistoryHeadRowV1[]): string {
  return rows.reduce<HistoryHeadRowV1 | undefined>((head, row) => (row.applied && row.editId !== undefined && (!head || row.seq > head.seq) ? row : head), undefined)?.editId ?? "";
}

/** 🔌️ The guest ports of one channel client per instance, the same for every browser host. */
export function agentGuestPortsV1(requireChannel: (instanceId: number) => AppChannelClient): Pick<PluginWasmHandle, "readAppChildHeads" | "readAppDocumentPack" | "readWindowConfigPacks" | "readStoreState" | "readDecodedState" | "readSnapshotPack" | "conflicts" | "readLocalInteraction"> {
  return {
    readAppChildHeads: (instanceId) => requireChannel(instanceId).readChildHeads(),
    readAppDocumentPack: async (instanceId) => {
      const frames = await requireChannel(instanceId).readDocument();
      const errorFrame = frames.find((frame): frame is Extract<AppFrameValue, { readonly Error: unknown }> => "Error" in frame);
      if (errorFrame) throw new Error(`readAppDocumentPack failed: ${faultDisplayMessage(errorFrame.Error.fault, decodePackValue)}`);
      const documentFrame = frames.find((frame): frame is Extract<AppFrameValue, { readonly Document: unknown }> => "Document" in frame);
      return documentFrame
        ? { pack: new Uint8Array(documentFrame.Document.pack), spr: new Uint8Array(documentFrame.Document.spr), ops: documentFrame.Document.ops }
        : null;
    },
    readWindowConfigPacks: (instanceId) => requireChannel(instanceId).readWindowConfigs(),
    readStoreState: async (instanceId, store) => requireChannel(instanceId).readStoreState(store),
    readDecodedState: async (instanceId, query) => requireChannel(instanceId).readDecodedState(query),
    readSnapshotPack: async (instanceId, query) => requireChannel(instanceId).readSnapshotPack(query),
    conflicts: async (instanceId, write) => {
      const channel = requireChannel(instanceId);
      const faultOf = (frames: readonly AppFrameValue[]): void => {
        const error = frames.find((frame): frame is Extract<AppFrameValue, { readonly Error: unknown }> => "Error" in frame);
        if (error) throw new Error(faultDisplayMessage(error.Error.fault, decodePackValue));
      };
      if (write) faultOf(await ("policy" in write ? channel.setMergePolicy(mergePolicyFromU8(write.policy) ?? "Normal") : channel.resolveConflict(write.conflictId, conflictResolutionFromU8(write.resolution) ?? "accept")));
      const frames = await channel.readConflicts();
      faultOf(frames);
      const read = frames.find((frame): frame is Extract<AppFrameValue, { readonly Conflicts: unknown }> => "Conflicts" in frame);
      if (!read) throw new Error("the channel answered no conflicts");
      return decodePackValue(Uint8Array.from(read.Conflicts.conflicts));
    },
    readLocalInteraction: async (instanceId, signal) => {
      const pages: Uint8Array[] = [];
      let length = 0;
      const identity = await requireChannel(instanceId).readLocalInteractionPages(async (page) => {
        length += page.bytes.length;
        if (length > LOCAL_INTERACTION_CAPTURE_MAX_BYTES) throw new Error("local-interaction.capture-length");
        pages.push(Uint8Array.from(page.bytes));
      }, signal);
      const bytes = new Uint8Array(length);
      let offset = 0;
      for (const page of pages) {
        bytes.set(page, offset);
        offset += page.length;
      }
      const capture = decodeLocalInteractionCaptureJson(bytes);
      if (!localInteractionIdentityEquals(capture.identity, identity)) throw new Error("local-interaction.capture-authority");
      return capture;
    },
  };
}

/** 🪪️ The live instance one guest call addresses. */
export type AgentGuestV1 = Readonly<{ pluginId: string; instanceId: number; artifactRef: string }>;
/** 🛑️ The cancellation state of one running guest call; the call installs how its own work is stopped. */
export type AgentGuestOperationV1 = { cancelled: boolean; cancel?: () => void | Promise<unknown> };

/** 📇️ Answers one guest call with exactly one frame; a kind the guest does not serve alone is refused. */
export async function answerAgentGuestCallV1(plugin: AgentPluginPortsV1 | undefined, guest: AgentGuestV1, command: ShellAppCommandV1, operation: AgentGuestOperationV1, timing: AgentArtifactTimingV1 = defaultAgentTiming): Promise<ShellAppFrameV1> {
  const { pluginId, instanceId } = guest;
  const missing = (port: string, german: string): ShellAppFrameV1 => shellAppFault("plugin.unavailable", `plugin \`${pluginId}\` exposes no ${port} port in this shell — Plugin \`${pluginId}\` stellt in dieser Shell keinen ${german} bereit`);
  switch (command.kind) {
    case "readHistory": {
      if (!plugin?.readHistory) return missing("history", "Verlaufszugang");
      const patch = await plugin.readHistory(instanceId);
      return { kind: "historySnapshot", artifactId: guest.artifactRef, headEditId: historyHeadEditIdV1(patch?.upserts ?? []), cursor: String(patch?.cursor ?? 0) };
    }
    case "readHistoryPatch":
    case "historyVerb":
      return plugin?.readHistory ? { kind: "state", state: await plugin.readHistory(instanceId) } : missing("history", "Verlaufszugang");
    case "readDecodedState":
      return plugin?.readDecodedState ? { kind: "state", state: await plugin.readDecodedState(instanceId, command.query) } : missing("decoded state", "Zustandszugang");
    case "readSnapshotPack":
      return plugin?.readSnapshotPack ? { kind: "snapshotPack", pack: await plugin.readSnapshotPack(instanceId, command.query) } : missing("snapshot", "Schnappschusszugang");
    case "readConflictState":
    case "resolveConflict":
    case "setMergePolicy": {
      if (!plugin?.conflicts) return missing("conflict", "Konfliktzugang");
      const write = command.kind === "resolveConflict" ? { conflictId: command.conflictId, resolution: command.resolution } : command.kind === "setMergePolicy" ? { policy: command.policy } : undefined;
      return { kind: "state", state: await plugin.conflicts(instanceId, write) };
    }
    case "readConfigState":
    case "readDraftState": {
      if (!plugin?.readStoreState) return missing("store", "Speicherzugang");
      const state = await plugin.readStoreState(instanceId, command.kind === "readConfigState" ? "config" : "draft");
      return { kind: "state", state: { ops: state.ops, pack: encodeChannelBase64(state.pack), spr: encodeChannelBase64(state.spr) } };
    }
    case "readWindowConfigState": {
      if (!plugin?.readWindowConfigPacks) return missing("window config", "Fensterkonfigurationszugang");
      const entries = await plugin.readWindowConfigPacks(instanceId);
      return { kind: "state", state: entries.map((entry) => ({ windowId: entry.window_id, windowKindId: entry.window_kind_id, envelope: encodeChannelBase64(Uint8Array.from(entry.envelope_pack)) })) };
    }
    case "readArtifact": {
      if (!plugin?.readAppDocumentPack) return shellAppFault("plugin.unavailable", `plugin \`${pluginId}\` exposes no document port in this shell — an agent needing a genesis read must resolve a headless context (\`--folder\`/\`--hub\`) — Plugin \`${pluginId}\` stellt in dieser Shell keinen Dokumentzugang bereit`);
      const document = await plugin.readAppDocumentPack(instanceId);
      return document ? { kind: "artifact", pack: document.pack, spr: document.spr } : shellAppFault("plugin.unavailable", `plugin \`${pluginId}\` instance ${instanceId} holds no document to read — die Instanz hält kein Dokument`);
    }
    case "readChildHeads": {
      if (!plugin?.readAppChildHeads) return missing("member", "Mitgliederzugang");
      const entries = await plugin.readAppChildHeads(instanceId);
      return { kind: "childHeads", members: entries.map((entry) => ({ key: `child:${entry.slot}/${entry.child_id}`, pack: new Uint8Array(entry.head_pack) })) };
    }
    case "readLocalInteraction": {
      if (!plugin?.readLocalInteraction) return missing("local interaction", "Auswahlzugang");
      const controller = new AbortController();
      operation.cancel = () => controller.abort();
      if (operation.cancelled) controller.abort();
      try {
        const capture = await plugin.readLocalInteraction(instanceId, controller.signal);
        if (operation.cancelled) return shellAppFault("budget.exceeded", "the interaction read was cancelled — das Lesen der Auswahl wurde abgebrochen");
        if (String(capture.identity.appInstanceId) !== String(instanceId)) return shellAppFault("app.command.rejected", "the interaction capture names a different instance — die Auswahl nennt eine andere Instanz");
        return { kind: "localInteraction", capture };
      } catch {
        return shellAppFault(operation.cancelled ? "budget.exceeded" : "plugin.unavailable", "the interaction capture could not be read — die Auswahl konnte nicht gelesen werden");
      }
    }
    case "exportMedia": {
    if (!plugin?.submitMediaExport || !plugin.readAppDocumentIdentity || !plugin.pollMediaExport || !plugin.cancelMediaExport || !plugin.takeMediaExportChunk) return missing("bounded media export", "begrenzten Medienexport");
    const cancelExport = plugin.cancelMediaExport;
    let handle: MediaExportHandle | undefined;
    const cancelled = (): ShellAppFrameV1 => shellAppFault("budget.exceeded", `the gateway cancelled the export — der Export wurde abgebrochen`);
    const sameHandle = (candidate: MediaExportHandle): boolean => handle !== undefined && ["app_instance_id", "parent_document_id", "operation_id", "base_revision", "generation"].every(field => candidate[field as keyof MediaExportHandle] === handle![field as keyof MediaExportHandle]);
    try {
      const started = timing.now();
      let latest = started;
      let advanced = started;
      let progress = -1n;
      const checkpoint = (): void => {
        const now = timing.now();
        if (!Number.isFinite(started) || started < 0 || !Number.isFinite(now) || now < latest) throw new Error("media-export.clock");
        latest = now;
        if (now - advanced >= exportOperationPolicy.maximumStallMs) throw new Error("media-export.deadline");
      };
      checkpoint();
      const identity = await plugin.readAppDocumentIdentity(instanceId);
      checkpoint();
      if (identity.app_instance_id !== instanceId || !identity.parent_document_id) throw new Error("media-export.document-owner");
      if (operation.cancelled) return cancelled();
      handle = await plugin.submitMediaExport(instanceId, command.port, identity.parent_document_id, identity.base_revision);
      if (handle.app_instance_id !== instanceId || handle.parent_document_id !== identity.parent_document_id || handle.base_revision !== identity.base_revision) throw new Error("media-export.authority-mismatch");
      let cancelSent = false;
      operation.cancel = async () => { if (cancelSent) return; cancelSent = true; await cancelExport(instanceId, handle!); };
      if (operation.cancelled) await operation.cancel();
      let complete: Awaited<ReturnType<typeof plugin.pollMediaExport>> | undefined;
      for (;;) {
        checkpoint();
        const status = await plugin.pollMediaExport(instanceId, handle);
        checkpoint();
        if (!sameHandle(status.handle)) throw new Error("media-export.status-owner");
        if (status.applied_progress > progress) [progress, advanced] = [status.applied_progress, latest];
        if (status.state === "cancelled") return cancelled();
        if (status.state === "failed") throw new Error(status.detail || "media-export.failed");
        if (status.state === "complete") { complete = status; break; }
        if (operation.cancelled) await operation.cancel();
        await timing.yieldTurn(exportOperationPolicy.pollIntervalMs);
      }
      if (complete.total_bytes < 0n || complete.total_bytes > BigInt(SEGMENTED_DOWNLOAD_CONTRACT.maximumTotalBytes) || complete.descriptor.length === 0 || complete.descriptor.length > exportOperationPolicy.maximumDescriptorBytes) throw new Error("media-export.capacity-or-descriptor");
      const chunks: Uint8Array[] = [];
      let bytes = 0;
      for (let page = 0; page < SEGMENTED_DOWNLOAD_CONTRACT.maximumOutstandingChunks; page++) {
        checkpoint();
        const chunk = await plugin.takeMediaExportChunk(instanceId, handle);
        checkpoint();
        if (!sameHandle(chunk.handle)) throw new Error("media-export.chunk-owner");
        bytes += chunk.data.byteLength;
        if (chunk.data.byteLength > 0) advanced = latest;
        if (chunk.data.byteLength > SEGMENTED_DOWNLOAD_CONTRACT.chunkBytes || bytes > SEGMENTED_DOWNLOAD_CONTRACT.maximumTotalBytes || BigInt(bytes) > complete.total_bytes) throw new Error("media-export.capacity");
        if (!operation.cancelled && chunk.data.byteLength > 0) chunks.push(chunk.data);
        if (chunk.terminal) {
          if (BigInt(bytes) !== complete.total_bytes) throw new Error("media-export.length");
          if (operation.cancelled) return cancelled();
          const data = new Uint8Array(bytes);
          let offset = 0;
          for (const chunk of chunks) { data.set(chunk, offset); offset += chunk.byteLength; }
          return { kind: "exported", port: command.port, descriptor: Uint8Array.from(complete.descriptor), data };
        }
        if (chunk.data.byteLength === 0) throw new Error("media-export.empty-page");
        await timing.yieldTurn(0);
      }
      throw new Error("media-export.page-capacity");
    } catch (error) {
      let detail = error instanceof Error ? error.message : "bounded media export failed";
      const code = operation.cancelled || detail === "media-export.deadline" ? "budget.exceeded" : "app.command.rejected";
      try { await operation.cancel?.(); } catch (cleanup) { detail += `; cancellation failed: ${cleanup instanceof Error ? cleanup.message : String(cleanup)}`; }
      return shellAppFault(code, detail);
    }
    }
    default:
      return shellAppFault("app.command.rejected", `\`${command.kind}\` is not answered by a guest alone — \`${command.kind}\` beantwortet kein Gast allein`);
  }
}
