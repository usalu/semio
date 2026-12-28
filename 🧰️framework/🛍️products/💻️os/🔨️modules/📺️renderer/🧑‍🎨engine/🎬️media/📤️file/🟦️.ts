/** 📤️ Static app declarations bind a checked export to its output port and downloadable representation. */
import { EXPORT_MEDIA_FILE_ACTION_ID, EXPORT_SNAPSHOT_FILE_ACTION_ID, NATURAL_FILE_PORT_ID, type AppDefinition, type MediaType } from "@semio-tech/framework";
import type { AppDocumentIdentity } from "@semio-tech/framework/wire-contracts";
import { decodePackValue } from "@semio-tech/framework/packs";
import { MediaExportReferenceRequired, receiveMediaExportBytes, type MediaTransportPort } from "../🚚️lifecycle/🟦️.ts";
import type { SegmentedDownloadSink, SegmentedDownloadSinkFactory } from "../../🧱️elements/📤️SegmentedDownload/🟦️.ts";

export type MediaFileExportV1 = {
  readonly outputPort: string;
  readonly filename: string;
  readonly mediaType: string;
  readonly formatKind: string;
  readonly portMediaType: MediaType;
};

export type MediaFileExportActionIdV1 = typeof EXPORT_MEDIA_FILE_ACTION_ID | typeof EXPORT_SNAPSHOT_FILE_ACTION_ID;

export type MediaFileExportOperationV1 = {
  readonly instanceId: number;
  readonly declaration: MediaFileExportV1;
  readonly port: MediaTransportPort & { readonly readAppDocumentIdentity: (instanceId: number) => Promise<AppDocumentIdentity> };
  readonly signal: AbortSignal;
  readonly current: () => boolean;
  readonly progress: (completed: number, total: number | null) => void;
  readonly sinkFactory: SegmentedDownloadSinkFactory;
  readonly yieldTurn?: () => Promise<void>;
  readonly beforeDelivery?: () => Promise<void>;
};

/** 🔌️ Resolves one unambiguous app-owned export declaration without trusting invocation arguments. */
export function declaredMediaFileExportV1(app: AppDefinition, actionId: MediaFileExportActionIdV1): MediaFileExportV1 | null {
  const commands = (app.commands ?? []).filter(command => command.id === actionId);
  if (commands.length === 0) return null;
  const value = (id: string): string | null => {
    const values = commands.map(command => {
      const found = command.args.filter(arg => arg.id === id);
      return found.length === 1 && typeof found[0]!.default === "string" ? found[0]!.default : null;
    });
    return values.every(value => value !== null && value === values[0]) ? values[0]! : null;
  };
  const outputPort = value("outputPort"), filename = value("filename"), mediaType = value("mediaType"), formatKind = value("formatKind");
  if (outputPort === null || filename === null || mediaType === null || formatKind === null || !outputPort || !formatKind || !/^[^\x00-\x1f\x7f/\\:*?"<>|]{1,128}$/u.test(filename) || filename.length > 128 || /[. ]$/u.test(filename) || /^(con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\.|$)/iu.test(filename) || !/^[a-z0-9!#$&^_.+-]+\/[a-z0-9!#$&^_.+-]+$/u.test(mediaType)) return null;
  const ports = app.io?.ports.filter(port => port.id === outputPort);
  if (ports?.length !== 1 || ports[0]!.direction !== "out") return null;
  return { outputPort, filename, mediaType, formatKind, portMediaType: ports[0]!.mediaType };
}

/** 🎛️ Resolves a producer for the exact native binary format selected by Save. */
export function declaredNaturalMediaFileExportV1(app: AppDefinition, format: Readonly<{formatKind: string; mediaType: string; binary: boolean}>, filename: string): MediaFileExportV1 | null {
  if (!format.binary) return null;
  const declaration = declaredMediaFileExportV1(app, EXPORT_MEDIA_FILE_ACTION_ID);
  return declaration?.outputPort === NATURAL_FILE_PORT_ID && declaration.formatKind === format.formatKind && declaration.mediaType === format.mediaType
    ? {...declaration, filename}
    : null;
}

/** 🧾️ Checks the completed binary representation against its declared port and format. */
export function mediaFileDescriptorMatchesV1(value: unknown, declaration: MediaFileExportV1): boolean {
  if (value === null || typeof value !== "object") return false;
  const descriptor = value as { portId?: unknown; mediaType?: { class?: unknown; form?: unknown }; wire?: { kind?: unknown; format_kind?: unknown } };
  return descriptor.portId === declaration.outputPort
    && descriptor.mediaType?.class === declaration.portMediaType.class
    && descriptor.mediaType?.form === declaration.portMediaType.form
    && descriptor.wire?.kind === "binary"
    && descriptor.wire.format_kind === declaration.formatKind;
}

function waitForDeliveryV1<T>(signal: AbortSignal, start: () => Promise<T>): Promise<T> {
  signal.throwIfAborted();
  const cancelled = Promise.withResolvers<never>();
  const onAbort = () => cancelled.reject(signal.reason);
  signal.addEventListener("abort", onAbort, { once: true });
  const result = Promise.resolve().then(() => { signal.throwIfAborted(); return start(); });
  return Promise.race([result, cancelled.promise]).finally(() => signal.removeEventListener("abort", onAbort));
}

async function retireDeliveryV1(sink: SegmentedDownloadSink, reason: unknown): Promise<void> {
  try { await sink.abort(reason); } catch {}
}

/** 💾️ Delivers fully drained bytes only while the original saved document revision still belongs to the caller. */
export async function downloadDeclaredMediaFileV1(operation: MediaFileExportOperationV1): Promise<boolean> {
  const { declaration, port, instanceId, signal } = operation;
  const cancelled = (): boolean => signal.aborted || !operation.current();
  const cancellationReason = () => signal.aborted ? signal.reason : "media-export.cancelled";
  const delivery: { sink?: SegmentedDownloadSink } = {};
  const abort = (reason: unknown): false => {
    const sink = delivery.sink;
    delete delivery.sink;
    if (sink !== undefined) void retireDeliveryV1(sink, reason);
    return false;
  };
  let closing = false;
  try {
    if (cancelled()) return false;
    const identity = await waitForDeliveryV1(signal, () => port.readAppDocumentIdentity(instanceId));
    if (cancelled()) return false;
    if (identity.app_instance_id !== instanceId || !identity.parent_document_id) throw new Error("media-export.document-owner");
    const sourceCurrent = (latest: AppDocumentIdentity): boolean => latest.app_instance_id === identity.app_instance_id && latest.parent_document_id === identity.parent_document_id && latest.base_revision === identity.base_revision;
    operation.progress(0, null);
    const exported = await receiveMediaExportBytes({
      instanceId, parentDocumentId: identity.parent_document_id, revision: identity.base_revision,
      outputPort: declaration.outputPort, mediaType: declaration.mediaType, port, cancelled,
      progress: status => operation.progress(Number(status.applied_progress > BigInt(Number.MAX_SAFE_INTEGER) ? BigInt(Number.MAX_SAFE_INTEGER) : status.applied_progress), status.total_bytes > 0n ? Number(status.total_bytes) : null),
      ...(operation.yieldTurn === undefined ? {} : { yieldTurn: operation.yieldTurn }),
    }, {
      begin: async descriptor => {
        if (!mediaFileDescriptorMatchesV1(decodePackValue(Uint8Array.from(descriptor)), declaration)) throw new Error("media-export.descriptor-mismatch");
        const latest = await waitForDeliveryV1(signal, () => port.readAppDocumentIdentity(instanceId));
        if (cancelled()) return;
        if (!sourceCurrent(latest)) throw new Error("media-export.source-changed");
        await waitForDeliveryV1(signal, async () => {
          const sink = await operation.sinkFactory(declaration.filename, declaration.mediaType);
          if (cancelled()) void retireDeliveryV1(sink, cancellationReason());
          else delivery.sink = sink;
        });
      },
      page: async (chunk, completed, total) => {
        const sink = delivery.sink;
        if (sink === undefined) throw new Error("media-export.sink-unavailable");
        await waitForDeliveryV1(signal, () => sink.write(chunk));
        if (!cancelled()) operation.progress(completed, total);
      },
    });
    if (!exported || cancelled()) return abort(cancellationReason());
    if (delivery.sink === undefined) throw new Error("media-export.sink-unavailable");
    if (operation.beforeDelivery !== undefined) await waitForDeliveryV1(signal, () => operation.beforeDelivery!());
    if (cancelled()) return abort(cancellationReason());
    const beforeDelivery = await waitForDeliveryV1(signal, () => port.readAppDocumentIdentity(instanceId));
    if (cancelled()) return abort(cancellationReason());
    if (!sourceCurrent(beforeDelivery)) throw new Error("media-export.source-changed");
    closing = true;
    await delivery.sink.close();
    return true;
  } catch (error) {
    if (!closing && cancelled()) return abort(cancellationReason());
    abort(error);
    throw error;
  }
}

/** 🔀️ Selects the prepared segmented producer or the same-revision native reference producer. */
export async function deliverNaturalMediaFileV1(
  segmented: (() => Promise<boolean>) | null,
  stillCurrent: () => Promise<void>,
  reference: () => Promise<void>,
): Promise<void> {
  if (segmented !== null) {
    try {
      if (!await segmented()) throw new Error("natural-file.export-owner-retired");
      return;
    } catch (reason) {
      if (!(reason instanceof MediaExportReferenceRequired)) throw reason;
      await stillCurrent();
    }
  }
  await reference();
}
