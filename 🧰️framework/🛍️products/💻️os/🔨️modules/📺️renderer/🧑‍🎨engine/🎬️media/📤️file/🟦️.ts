/** 📤️ Static app declarations bind a checked export to its output port and downloadable representation. */
import { EXPORT_MEDIA_FILE_ACTION_ID, EXPORT_PLAYBACK_FILE_ACTION_ID, KEEP_PLAYBACK_ARTIFACT_ACTION_ID, EXPORT_SNAPSHOT_FILE_ACTION_ID, NATURAL_FILE_PORT_ID, type AppDefinition, type MediaType } from "@semio-tech/framework";
import type { AppDocumentIdentity } from "@semio-tech/framework/wire-contracts";
import { decodePackValue } from "@semio-tech/framework/packs";
import { MEDIA_PLAYBACK_OUTPUT_PORT, type MediaTransportResource } from "../../../../🔌️plugin/🪟️window-kits/🎬️media/🟦️.ts";
import { MediaExportReferenceRequired, receiveMediaExportBytes, type MediaTransportPort } from "../🚚️lifecycle/🟦️.ts";
import type { SegmentedDownloadSink } from "../../🧱️elements/📤️SegmentedDownload/🟦️.ts";


export type NaturalMediaFileFormatV1 = Readonly<{ formatKind: string; mediaType: string; extension: string }>;

export type MediaFileDeliverySinkV1 = SegmentedDownloadSink & {
  readonly prepareClose?: () => Promise<void>;
};

export type NaturalMediaFileExportTransportV1 = Readonly<{
  id: string;
  label: Readonly<Record<string, string>>;
  prepare(filename: string, signal: AbortSignal): Readonly<{
    filename: string;
    mediaType: string;
    wrap(sink: SegmentedDownloadSink): Promise<MediaFileDeliverySinkV1>;
  }>;
}>;

export type MediaFileExportV1 = {
  readonly outputPort: string;
  readonly filename: string;
  readonly mediaType: string;
  readonly formatKind: string;
  readonly portMediaType: MediaType;
};

export type MediaFileExportActionIdV1 = typeof EXPORT_MEDIA_FILE_ACTION_ID | typeof EXPORT_PLAYBACK_FILE_ACTION_ID | typeof KEEP_PLAYBACK_ARTIFACT_ACTION_ID | typeof EXPORT_SNAPSHOT_FILE_ACTION_ID | `exportMediaFile:${string}`;

/** 🖼️ Recognizes shell media export commands, including qualified requests for later validation. */
export function isMediaFileExportActionV1(id: string): id is MediaFileExportActionIdV1 {
  return id === EXPORT_MEDIA_FILE_ACTION_ID || id === EXPORT_PLAYBACK_FILE_ACTION_ID || id === KEEP_PLAYBACK_ARTIFACT_ACTION_ID || id === EXPORT_SNAPSHOT_FILE_ACTION_ID || id.startsWith(`${EXPORT_MEDIA_FILE_ACTION_ID}:`);
}

export type PlaybackFileSelection = MediaTransportResource & { readonly windowId: string };

function validWindowGeneration(value: unknown): value is string {
  return typeof value === "string" && /^(0|[1-9][0-9]{0,19})$/.test(value) && BigInt(value) <= 0xffff_ffff_ffff_ffffn && BigInt(value).toString() === value;
}

/** 🎧️ Reads the playback addresses captured by a control in the owning window. */
export function playbackFileSelectionV1(args: unknown, owner: { readonly windowId: string; readonly instanceId: number; readonly controllerId: string }): PlaybackFileSelection | null {
  if (args === null || typeof args !== "object") return null;
  const { windowId, parentDocumentId, revision, generation, variant, windowConfigGeneration } = args as Record<string, unknown>;
  if (windowId !== owner.windowId || typeof parentDocumentId !== "string" || parentDocumentId.length === 0 || parentDocumentId.length > 512
    || typeof revision !== "string" || typeof generation !== "string" || typeof variant !== "number"
    || windowConfigGeneration !== undefined && !validWindowGeneration(windowConfigGeneration)) return null;
  return { kind: "artifact-media-export", appInstanceId: owner.instanceId, controllerId: owner.controllerId, outputPort: MEDIA_PLAYBACK_OUTPUT_PORT,
    windowId: owner.windowId, parentDocumentId, revision, generation, variant,
    ...(windowConfigGeneration === undefined ? {} : { windowConfigGeneration }) };
}

export type MediaFileExportOperationV1 = {
  readonly instanceId: number;
  readonly declaration: MediaFileExportV1;
  readonly selection?: PlaybackFileSelection;
  readonly variant?: number;
  readonly port: MediaTransportPort & { readonly readAppDocumentIdentity: (instanceId: number) => Promise<AppDocumentIdentity> };
  readonly signal: AbortSignal;
  readonly current: () => boolean;
  readonly progress: (completed: number, total: number | null) => void;
  readonly sinkFactory: (filename: string, mediaType: string) => Promise<MediaFileDeliverySinkV1>;
  readonly yieldTurn?: () => Promise<void>;
  readonly beforeDelivery?: () => Promise<void>;
};

/** 🔌️ Resolves one unambiguous app-owned export declaration without trusting invocation arguments. */
export function declaredMediaFileExportV1(app: AppDefinition, actionId: MediaFileExportActionIdV1): MediaFileExportV1 | null {
  if (!isMediaFileExportActionV1(actionId)) return null;
  const prefix = `${EXPORT_MEDIA_FILE_ACTION_ID}:`;
  const qualified = actionId.startsWith(prefix) ? actionId.slice(prefix.length) : null;
  if (qualified !== null && (qualified.length === 0 || qualified.length > 128 || /[^A-Za-z0-9._:-]/.test(qualified))) return null;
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
  if (qualified !== null && (qualified !== outputPort || outputPort === MEDIA_PLAYBACK_OUTPUT_PORT)) return null;
  const ports = app.io?.ports.filter(port => port.id === outputPort);
  if (ports?.length !== 1 || ports[0]!.direction !== "out" || (actionId === EXPORT_PLAYBACK_FILE_ACTION_ID || actionId === KEEP_PLAYBACK_ARTIFACT_ACTION_ID) && outputPort !== MEDIA_PLAYBACK_OUTPUT_PORT) return null;
  return { outputPort, filename, mediaType, formatKind, portMediaType: ports[0]!.mediaType };
}

/** 🎚️ Validates the generic export choice against every static command declaration. */
export function selectedMediaFileVariantV1(app: AppDefinition, actionId: MediaFileExportActionIdV1, args?: unknown): number | null {
  const commands = (app.commands ?? []).filter(command => command.id === actionId);
  if (!commands.length || actionId === EXPORT_PLAYBACK_FILE_ACTION_ID) return null;
  const number = (value: unknown): number | null => {
    if (typeof value !== "string" || !/^(?:0|[1-9][0-9]*)$/.test(value)) return null;
    const parsed = Number(value);
    return Number.isInteger(parsed) && parsed <= 0xffff_ffff && String(parsed) === value ? parsed : null;
  };
  const requested = args !== null && typeof args === "object" ? (args as Record<string, unknown>).variant : undefined;
  let agreed: string | undefined, selected: number | null = null;
  for (const command of commands) {
    const fields = command.args.filter(arg => arg.id === "variant");
    if (fields.length > 1) return null;
    if (!fields.length) { if (requested !== undefined) return null; if (agreed !== undefined && agreed !== "none") return null; agreed = "none"; selected = 0; continue; }
    const field = fields[0]!;
    if (field.schema?.kind !== "string" || field.schema.optionSource != null || !field.schema.options?.length) return null;
    const options = field.schema.options.map(option => number(option.value));
    const initial = number(field.default);
    if (initial === null || options.some(option => option === null) || new Set(options).size !== options.length || !options.includes(initial)) return null;
    const signature = JSON.stringify([initial, [...options].sort((a, b) => a! - b!)]);
    if (agreed !== undefined && agreed !== signature) return null;
    agreed = signature;
    selected = requested === undefined ? initial : number(requested);
    if (selected === null || !options.includes(selected)) return null;
  }
  return selected;
}

/** 🎛️ Resolves the declared byte-stream producer for the selected natural file format. */
export function declaredNaturalMediaFileExportV1(app: AppDefinition, format: Readonly<{formatKind: string; mediaType: string; extension: string}>, filename: string): MediaFileExportV1 | null {
  const declaration = declaredMediaFileExportV1(app, EXPORT_MEDIA_FILE_ACTION_ID);
  return declaration?.outputPort === NATURAL_FILE_PORT_ID && declaration.formatKind === format.formatKind && declaration.mediaType === format.mediaType
    && /^\.[A-Za-z0-9]+$/u.test(format.extension) && declaration.filename.toLowerCase().endsWith(format.extension.toLowerCase())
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
  const { declaration, port, instanceId, signal, selection } = operation;
  const cancelled = (): boolean => signal.aborted || !operation.current();
  const cancellationReason = () => signal.aborted ? signal.reason : "media-export.cancelled";
  const delivery: { sink?: MediaFileDeliverySinkV1 } = {};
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
    let generation: bigint | undefined;
    if (selection !== undefined) {
      if (selection.appInstanceId !== instanceId || selection.outputPort !== MEDIA_PLAYBACK_OUTPUT_PORT || selection.outputPort !== declaration.outputPort
        || !Number.isInteger(selection.variant) || selection.variant < 0 || selection.variant > 0xffff_ffff
        || !/^[1-9][0-9]{0,19}$/.test(selection.generation)
        || typeof selection.windowId !== "string" || selection.windowId.length === 0 || [...selection.windowId].length > 512
        || selection.windowConfigGeneration !== undefined && !validWindowGeneration(selection.windowConfigGeneration)) throw new Error("media-export.selection-mismatch");
      generation = BigInt(selection.generation);
      if (generation > 0xffff_ffff_ffff_ffffn) throw new Error("media-export.selection-mismatch");
      if (selection.parentDocumentId !== identity.parent_document_id
        || selection.revision !== String(identity.base_revision)) throw new Error("media-export.source-changed");
    }
    const sourceCurrent = (latest: AppDocumentIdentity): boolean => latest.app_instance_id === identity.app_instance_id && latest.parent_document_id === identity.parent_document_id && latest.base_revision === identity.base_revision;
    operation.progress(0, null);
    const exported = await receiveMediaExportBytes({
      instanceId, parentDocumentId: identity.parent_document_id, revision: identity.base_revision,
      outputPort: declaration.outputPort, mediaType: declaration.mediaType, port, cancelled,
      variant: selection?.variant ?? operation.variant ?? 0,
      ...(selection?.windowConfigGeneration === undefined ? {} : { windowId: selection.windowId, windowConfigGeneration: BigInt(selection.windowConfigGeneration) }),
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
    }, generation);
    if (!exported || cancelled()) return abort(cancellationReason());
    const sink = delivery.sink;
    if (sink === undefined) throw new Error("media-export.sink-unavailable");
    const { prepareClose } = sink;
    if (prepareClose !== undefined) await waitForDeliveryV1(signal, () => prepareClose.call(sink));
    if (cancelled()) return abort(cancellationReason());
    if (operation.beforeDelivery !== undefined) await waitForDeliveryV1(signal, () => operation.beforeDelivery!());
    if (cancelled()) return abort(cancellationReason());
    const beforeDelivery = await waitForDeliveryV1(signal, () => port.readAppDocumentIdentity(instanceId));
    if (cancelled()) return abort(cancellationReason());
    if (!sourceCurrent(beforeDelivery)) throw new Error("media-export.source-changed");
    closing = true;
    await sink.close();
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
