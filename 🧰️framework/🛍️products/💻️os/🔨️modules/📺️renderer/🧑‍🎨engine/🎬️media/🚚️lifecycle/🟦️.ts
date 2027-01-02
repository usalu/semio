import { faultNotice, SemioFaultError, type AppDefinition, type Fault } from "@semio-tech/framework";
import type { MediaExportHandle, MediaExportStatus } from "@semio-tech/framework-os";
import { MEDIA_PLAYBACK_OUTPUT_PORT } from "../../../../🔌️plugin/🪟️window-kits/🎬️media/🟦️.ts";
import { SEGMENTED_DOWNLOAD_CONTRACT } from "../../🧱️elements/📤️SegmentedDownload/🟦️.ts";
import policy from "./🧬️schema/🔣️.json" with { type: "json" };
import playbackLabels from "./playback-labels.json" with { type: "json" };

export const MEDIA_EXPORT_OPERATION_POLICY = policy.const;

/** 🧯️ A terminal app poll refusal retains its authenticated fault. */
export class MediaExportTerminalFault extends SemioFaultError {
  constructor(fault: Fault) { super(fault); this.name = "MediaExportTerminalFault"; }
}

/** 📣️ A localized declared refusal with its terminal lifecycle state. */
export class MediaExportNotice extends Error {
  constructor(readonly notice: string | null, readonly terminal: boolean) {
    super(notice ?? "media-export.refused");
    this.name = "MediaExportNotice";
  }
}

/** 🪪️ Resolves only an app refusal owned by the current plugin, app and instance. */
export function mediaAppFaultNotice(error: SemioFaultError, app: Pick<AppDefinition, "id" | "faultNotices">, pluginId: string, instanceId: number, locale: Parameters<typeof faultNotice>[3], terminology: Parameters<typeof faultNotice>[2]): string | null {
  const fault = error.fault, scope = fault.scope;
  if (fault.origin !== "app" || scope.pluginId !== undefined && scope.pluginId !== pluginId || scope.appId !== undefined && scope.appId !== app.id || scope.instanceId !== undefined && scope.instanceId !== String(instanceId)) return null;
  return faultNotice(fault, app.faultNotices ?? [], terminology, locale)?.text ?? null;
}


/** 🌍️ The playback status labels for an explicit supported locale. */
export function mediaPlaybackLabelsV1(locale: "en" | "de") { return playbackLabels[locale]; }

export type MediaExportChunk = {
  readonly handle: MediaExportHandle;
  readonly data: Uint8Array;
  readonly terminal: boolean;
};

export type MediaTransportPort = {
  readonly submitMediaExport: (instanceId: number, port: string, parentDocumentId: string, revision: bigint, variant?: number, windowId?: string, windowConfigGeneration?: bigint, checkpoint?: string) => Promise<MediaExportHandle>;
  readonly pollMediaExport: (instanceId: number, handle: MediaExportHandle) => Promise<MediaExportStatus>;
  readonly cancelMediaExport: (instanceId: number, handle: MediaExportHandle) => Promise<void>;
  readonly takeMediaExportChunk: (instanceId: number, handle: MediaExportHandle) => Promise<MediaExportChunk>;
};

/** 🪟️ The owner a media host renders for: the app instance and controller that own the window, the window itself and the port its exports travel through. */
export type MediaTransportOwnerV1 = {
  readonly instanceId: number;
  readonly controllerId: string;
  readonly windowId: string;
  readonly port: MediaTransportPort;
  /** ✂️ Dispatches an editor action raised by the transport (a range cut) through the owner app's ordinary action path, so it runs, publishes and undoes through history like any other edit. */
  readonly apply?: (action: string, args: Readonly<Record<string, unknown>>) => void;
};

export type MediaExportOperation = {
  readonly instanceId: number;
  readonly parentDocumentId: string;
  readonly revision: bigint;
  readonly outputPort: string;
  readonly variant?: number;
  readonly windowId?: string;
  readonly windowConfigGeneration?: bigint;
  readonly mediaType: string;
  readonly port: MediaTransportPort;
  readonly cancelled: () => boolean;
  readonly progress: (status: MediaExportStatus) => void;
  readonly yieldTurn?: () => Promise<void>;
  readonly now?: () => number;
};

export type MediaTransportOperation = Omit<MediaExportOperation, "outputPort"> & { readonly generation: bigint };

export type MediaTransportBytes = {
  readonly chunks: readonly Uint8Array[];
  readonly mediaType: string;
};

export type MediaExportBytes = MediaTransportBytes & { readonly descriptor: readonly number[] };

/** 🪪️ Verifies every specified field of the media operation authority. */
export function assertMediaExportAuthority(handle: MediaExportHandle, expected: Partial<MediaExportHandle>): void {
  for (const field of Object.keys(expected) as (keyof MediaExportHandle)[]) if (handle[field] !== expected[field]) throw new Error("media-export.authority-mismatch");
}

function sameHandle(left: MediaExportHandle, right: MediaExportHandle): boolean {
  return left.app_instance_id === right.app_instance_id
    && left.parent_document_id === right.parent_document_id
    && left.operation_id === right.operation_id
    && left.base_revision === right.base_revision
    && left.generation === right.generation;
}

function exactHandle(handle: MediaExportHandle, operation: MediaExportOperation, generation: bigint | undefined): boolean {
  return handle.app_instance_id === operation.instanceId
    && handle.parent_document_id === operation.parentDocumentId
    && handle.base_revision === operation.revision
    && (generation === undefined || handle.generation === generation);
}

function nextTurn(): Promise<void> {
  return new Promise((resolve) => globalThis.setTimeout(resolve, MEDIA_EXPORT_OPERATION_POLICY.pollIntervalMs));
}

async function cancelRunning(operation: MediaExportOperation, handle: MediaExportHandle): Promise<void> {
  await operation.port.cancelMediaExport(operation.instanceId, handle);
}

export type MediaExportReceiverV1 = Readonly<{
  begin: (descriptor: readonly number[], total: number) => Promise<void> | void;
  page: (chunk: Uint8Array, completed: number, total: number) => Promise<void> | void;
}>;

/** 🧭️ The authenticated producer declined before offering a descriptor or a byte page. */
export class MediaExportReferenceRequired extends Error {}

async function receiveExport(operation: MediaExportOperation, receiver: MediaExportReceiverV1, generation?: bigint): Promise<MediaExportStatus | null> {
  const yieldTurn = operation.yieldTurn ?? nextTurn;
  const now = operation.now ?? (() => globalThis.performance.now());
  const started = now();
  let latest = started;
  let advanced = started;
  let phase = "submit", state = "pending", polls = 0, pollAwaitMs = 0, pollAwaitTotalMs = 0, pollAwaitMaxMs = 0;
  let observedProgress = "0", lastSample = started, lastSignature = "";
  let deliveryPages = 0, bytes = 0n;
  const detail = (current: number, reason: string) => ({ instanceId: operation.instanceId, outputPort: operation.outputPort, phase, state, progress: observedProgress, polls, elapsedMs: Math.max(0, current - started), pollAwaitMs, pollAwaitTotalMs, pollAwaitMaxMs, deliveryPages, deliveryBytes: bytes.toString(), reason });
  const sample = (current: number, reason: string): void => {
    try { globalThis.performance?.measure("semio.media.export.poll", { start: started, end: current, detail: detail(current, reason) }); } catch {}
    lastSample = current;
  };
  const checkpoint = (): void => {
    const current = now();
    if (!Number.isFinite(started) || started < 0 || !Number.isFinite(current) || current < latest) throw new Error("media-export.clock");
    latest = current;
    if (current - advanced >= MEDIA_EXPORT_OPERATION_POLICY.maximumStallMs) {
      sample(current, "deadline");
      throw new Error("media-export.deadline", { cause: detail(current, "deadline") });
    }
  };
  checkpoint();
  if (operation.cancelled()) { sample(now(), "caller-cancelled"); return null; }
  if ((operation.windowId === undefined) !== (operation.windowConfigGeneration === undefined)
    || operation.windowId !== undefined && (operation.windowId.length === 0 || [...operation.windowId].length > 512)
    || operation.windowConfigGeneration !== undefined && (operation.windowConfigGeneration < 0n || operation.windowConfigGeneration > 0xffff_ffff_ffff_ffffn)) throw new Error("media-export.window-scope");
  const handle = operation.windowId === undefined
    ? await operation.port.submitMediaExport(operation.instanceId, operation.outputPort, operation.parentDocumentId, operation.revision, operation.variant ?? 0)
    : await operation.port.submitMediaExport(operation.instanceId, operation.outputPort, operation.parentDocumentId, operation.revision, operation.variant ?? 0, operation.windowId, operation.windowConfigGeneration);
  if (!exactHandle(handle, operation, generation)) throw new Error("media-export.owner");
  let cancellation: Promise<void> | undefined;
  const cancelOnce = () => cancellation ??= cancelRunning(operation, handle);
  phase = "poll";
  sample(now(), "submit");
  let status: MediaExportStatus;
  let progress = 0n;
  try {
    checkpoint();
    if (operation.cancelled()) {
      sample(now(), "caller-cancelled");
      await cancelOnce();
      return null;
    }
    for (;;) {
      checkpoint();
      const pollStarted = now();
      if (polls === 0 || pollStarted - lastSample >= 10_000) sample(pollStarted, "poll-start");
      status = await operation.port.pollMediaExport(operation.instanceId, handle);
      const pollFinished = now();
      polls += 1;
      pollAwaitMs = Math.max(0, pollFinished - pollStarted);
      pollAwaitTotalMs += pollAwaitMs;
      pollAwaitMaxMs = Math.max(pollAwaitMaxMs, pollAwaitMs);
      state = status.state;
      observedProgress = status.applied_progress.toString();
      const signature = `${state}:${observedProgress}`;
      if (signature !== lastSignature || pollFinished - lastSample >= 10_000) {
        sample(pollFinished, signature !== lastSignature ? "progress" : "interval");
        lastSignature = signature;
      }
      checkpoint();
      if (!sameHandle(status.handle, handle)) throw new Error("media-export.status-owner");
      if (status.state !== "running") break;
      if (status.applied_progress < progress) throw new Error("media-export.progress-regression");
      if (status.applied_progress > progress) advanced = latest;
      progress = status.applied_progress;
      if (operation.cancelled()) {
        sample(now(), "caller-cancelled");
        await cancelOnce();
        return null;
      }
      operation.progress(status);
      await yieldTurn();
    }
  } catch (error) {
    if (!(error instanceof MediaExportTerminalFault)) await cancelOnce().catch(() => {});
    throw error;
  }
  if (status.state === "cancelled") { sample(now(), "producer-cancelled"); return null; }
  if (status.state === "failed") {
    if (status.detail === "media-export.reference-required" && status.total_bytes === 0n && status.descriptor.length === 0) throw new MediaExportReferenceRequired(status.detail);
    throw new Error(status.detail || "media-export.failed");
  }

  let refusal: Error | null = null;
  if (status.mime_type !== operation.mediaType) refusal = new Error("media-export.media-type");
  if (status.descriptor.length === 0 || status.descriptor.length > MEDIA_EXPORT_OPERATION_POLICY.maximumDescriptorBytes) refusal ??= new Error("media-export.descriptor-capacity");
  if (status.total_bytes < 0n || status.total_bytes > BigInt(SEGMENTED_DOWNLOAD_CONTRACT.maximumTotalBytes)) refusal ??= new Error("media-export.capacity");
  const total = Number(status.total_bytes);
  let deliveryRefusal: { reason: unknown } | undefined;
  let drained = false;
  phase = "delivery";
  advanced = latest;
  sample(now(), "delivery-start");
  try {
    if (!operation.cancelled() && refusal === null) {
      try { await receiver.begin(status.descriptor, total); }
      catch (reason) { deliveryRefusal = { reason }; }
    }
    const maximumPages = SEGMENTED_DOWNLOAD_CONTRACT.maximumOutstandingChunks;
    for (let page = 1; page <= maximumPages + 1; page += 1) {
      checkpoint();
      if (operation.cancelled()) {
        sample(now(), "caller-cancelled");
        await cancelOnce();
        return null;
      }
      const chunk = await operation.port.takeMediaExportChunk(operation.instanceId, handle);
      checkpoint();
      deliveryPages = page;
      if (chunk.data.byteLength > 0) advanced = latest;
      if (!sameHandle(chunk.handle, handle)) refusal ??= new Error("media-export.chunk-owner");
      if (page > maximumPages && (!chunk.terminal || chunk.data.byteLength !== 0)) refusal ??= new Error("media-export.pages");
      bytes += BigInt(chunk.data.byteLength);
      if (chunk.data.byteLength > SEGMENTED_DOWNLOAD_CONTRACT.chunkBytes || bytes > BigInt(SEGMENTED_DOWNLOAD_CONTRACT.maximumTotalBytes)) refusal ??= new Error("media-export.capacity");
      if (chunk.terminal) {
        drained = true;
        if (bytes !== status.total_bytes) refusal ??= new Error("media-export.length");
      }
      if (bytes > status.total_bytes) refusal ??= new Error("media-export.length");
      if (!operation.cancelled() && refusal === null && deliveryRefusal === undefined && chunk.data.byteLength > 0) {
        try { await receiver.page(chunk.data, Number(bytes), total); }
        catch (reason) { deliveryRefusal = { reason }; }
      }
      if (operation.cancelled()) {
        sample(now(), "caller-cancelled");
        if (!chunk.terminal) await cancelOnce();
        return null;
      }
      if (chunk.terminal) {
        if (refusal) throw refusal;
        if (deliveryRefusal !== undefined) throw deliveryRefusal.reason;
        sample(now(), "delivery-complete");
        return status;
      }
      if (chunk.data.byteLength === 0) throw refusal ?? new Error("media-export.empty-page");
      const current = now();
      if (current - lastSample >= 10_000) sample(current, "delivery-interval");
      await operation.yieldTurn?.();
    }
    throw refusal ?? new Error("media-export.pages");
  } catch (error) {
    if (!drained) await cancelOnce().catch(() => {});
    throw error;
  }
}

async function collectExport(operation: MediaExportOperation, generation?: bigint): Promise<MediaExportBytes | null> {
  const chunks: Uint8Array[] = [];
  const status = await receiveExport(operation, { begin: () => {}, page: chunk => { chunks.push(chunk); } }, generation);
  return status === null ? null : { chunks, mediaType: status.mime_type, descriptor: status.descriptor };
}

/** 🚚️ Delivers one authenticated page per port round trip, drains after receiver refusals, and retires on cancellation or an empty nonterminal page. */
export async function receiveMediaExportBytes(operation: MediaExportOperation, receiver: MediaExportReceiverV1, generation?: bigint): Promise<boolean> {
  return await receiveExport(operation, receiver, generation) !== null;
}

/** 📤️ Collects a declared output under one saved document revision and the producer's exact returned handle. */
export function collectMediaExportBytes(operation: MediaExportOperation): Promise<MediaExportBytes | null> {
  return collectExport(operation);
}

/** 🌊 Drives one exact playback generation serially and drains every completed page before returning. */
export function collectMediaTransportBytes(operation: MediaTransportOperation): Promise<MediaTransportBytes | null> {
  return collectExport({ ...operation, outputPort: MEDIA_PLAYBACK_OUTPUT_PORT }, operation.generation);
}
