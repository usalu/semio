/** 📤️ The host effects that hand a document out: media downloads, video render and icon render exports.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | useApplyHostEffects}: each function is one effect arm of the `applyHostEffects` pass, moved verbatim. */
import type { OpenWithPromptHostV1 } from "../../🧭️open-with/🟦️.tsx";
import { localizedLabelTextV1 } from "../../📣️replay-refusal/🟦️.ts";
import { hostContinuations } from "@semio-tech/framework/async/continuation";
import { copyIconClipboardV1 } from "./📋️clipboard/🟦️.ts";
import { deliverIconExport } from "../../../🖼️IconRenderHost/📤️export/📬️delivery/🟦️.ts";
import { renderIconExportRequest } from "../../../🖼️IconRenderHost/🚚️request/🟦️.ts";
import { type Effect } from "@semio-tech/framework";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { downloadInlineBase64V1, downloadMediaExportBlob, downloadMediaExportBytes, downloadMediaExport, INLINE_BASE64_DOWNLOAD_THRESHOLD, mediaExportEncodingText, shellSegmentedDownloadSinkFactory } from "../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { drainSegmentedMediaExport, SEGMENTED_DOWNLOAD_MARKER_PREFIX } from "../../../📤️SegmentedDownload/🟦️.ts";
import { claimedDownloadHandle, CLAIMED_DOWNLOAD_MARKER_PREFIX, drainClaimedDownload } from "../../../📤️ClaimedDownload/🟦️.ts";
import { browserVideoRenderEnvironmentV1, runVideoRenderExportV1 } from "../../../🎥️VideoRenderHost/🟦️.ts";
import { documentExportFailureNoticeV1, documentLoadCancelledV1, documentTransferNoticeCodeV1, documentTransferNoticeTextV1, type DocumentTransferNoticeV1 } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import type { ShellCoreAfterSpawnedSession } from "../../🛫️spawned-session/🟦️.ts";
import type { ShellEffectOwnerForward } from "../../🧩️shell-core-state/🟦️.ts";
import { beginCurrentByteFileReadV1, CURRENT_BYTE_REFERENCE_CAPABILITY, RETAINED_BYTE_RANGE_ENCODING, type CurrentByteReferenceQuery } from "@semio-tech/framework/browser-bundle/document-query";
import { guestBlobStore } from "../../../🔌️PluginRuntime/🛰️runtime-singletons/guest-blob-effect.ts";
import { fetchWantedBlobBytes } from "../../../../../../🏪️store/👷️worker/🫧️blob-transfer/🙋️want/🟦️.ts";
import { deliverRetainedZipPlan, deliverSegmentedRetainedZipPlan, RETAINED_ZIP_ENCODING, RETAINED_ZIP_PLAN_MEDIA_TYPE, RetainedZipArchiveSizeRefusal } from "./🗜️retained-zip/🟦️.ts";
import { deliverRetainedByteRangeV1 } from "./🪣️retained-range/🟦️.ts";
import { deliverByteFileDownloadV1 } from "./🫙️byte-file/🟦️.ts";
import { DOCUMENT_ORIGINAL_MAXIMUM_BYTES } from "../../../🛠️ShellHelpers/🗄️document-originals/🟦️.ts";
import { resolveWorldSurfacePaints } from "../../../🌐️World3dHost/🎨️mesh-render/🖌️mesh-style-palette/🟦️.ts";
import { MESH_PARTS_MEDIA_TYPE, MeshPartFaultV1, meshPartFaultTextV1 } from "./🧊️mesh-parts/📋️contract.ts";


/** 📐️ The largest exported file that can be picked again here: the bound of the paged import route (`MAXIMUM_BYTES`, 32 MiB). */
export const REOPENABLE_EXPORT_BYTES_V1 = 33_554_432;

/** 📣️ What a person is told about an export too large to open again here; only for the two text formats a program imports. */
export const exportBeyondReopeningTextV1 = (filename: string, bytes: number, locale: string): string | null => {
  if (bytes <= REOPENABLE_EXPORT_BYTES_V1 || !/\.(svg|json)$/i.test(filename)) return null;
  return localizedLabelTextV1({ en: "Larger than 32 MiB, so it cannot be opened again here; other programs can read it.", de: "Größer als 32 MiB und damit hier nicht wieder zu öffnen; andere Programme können sie lesen." }, locale);
};

/** ✋️ Whether a download ended because whoever asked for it is gone: nothing was saved, and the person has to be told. */
export const retiredDownloadV1 = (error: unknown): boolean => error instanceof Error && /^(?:(?:segmented|claimed|inline-base64)-download-owner-retired|retained-(?:zip|byte-range)\.owner-retired)$/.test(error.message);

/** 💾️ Delivers a media export as a download and answers the sentence that says so with the file name; a delivery that fails or is cancelled
 * is announced here and answers `null`. */
export async function applyDownloadMediaExportEffect(context: DownloadMediaExportContext & Pick<ShellCoreAfterSpawnedSession, "uiLocaleRef" | "showTransientNoticeRef">): Promise<string | null> {
  const { effect, effectOwner, isCurrentEffectOwner, segmentedDownloadAbortRef, uiLocaleRef, showTransientNoticeRef } = context;
  const text = (notice: DocumentTransferNoticeV1, maximumBytes?: number) => documentTransferNoticeTextV1(notice, effect.downloadMediaExport.filename, uiLocaleRef.current, maximumBytes);
  try {
    const delivered = await deliverDownloadMediaExport(context);
    const tooLarge = exportBeyondReopeningTextV1(delivered.filename, delivered.bytes, uiLocaleRef.current);
    if (tooLarge === null) return text("exported");
    showTransientNoticeRef.current(`${text("exported")} ${tooLarge}`, "warning", "document.export-not-reopenable");
    return null;
  } catch (error) {
    if (!isCurrentEffectOwner(effectOwner)) throw error;
    if (error instanceof MeshPartFaultV1) {
      console.warn(`[os-shell] media export of "${effect.downloadMediaExport.filename}" refused`, error);
      showTransientNoticeRef.current(localizedLabelTextV1(meshPartFaultTextV1(error.part), uiLocaleRef.current), "warning", "document.export-mesh-part-unreadable");
      return null;
    }
    if (error instanceof RetainedZipArchiveSizeRefusal && !segmentedDownloadAbortRef.current.signal.aborted) {
      const notice = "export-size-limit";
      showTransientNoticeRef.current(text(notice, error.maximumBytes), "warning", documentTransferNoticeCodeV1(notice));
      return null;
    }
    const aborted = documentLoadCancelledV1(error, segmentedDownloadAbortRef.current.signal);
    if (!aborted) console.error(`[os-shell] media export of "${effect.downloadMediaExport.filename}" failed`, error);
    const cancelled = aborted || segmentedDownloadAbortRef.current.signal.aborted;
    const notice = cancelled ? "export-cancelled" : documentExportFailureNoticeV1(error);
    showTransientNoticeRef.current(text(notice), "warning", documentTransferNoticeCodeV1(notice));
    return null;
  }
}

async function loadRetainedDownloadBlob(hash: string, signal: AbortSignal): Promise<Uint8Array | undefined> {
  const local = async () => (await guestBlobStore().get(hash))?.bytes;
  return (await local()) ?? fetchWantedBlobBytes(hash, local, signal);
}

type DownloadMediaExportContext = Pick<ShellCoreAfterSpawnedSession, "segmentedDownloadAbortRef" | "isCurrentEffectOwner" | "documentTransferRef"> & Partial<Pick<ShellCoreAfterSpawnedSession, "scope">> & {
  readonly effect: Extract<Effect, Readonly<Record<"downloadMediaExport", unknown>>>;
  readonly baseSession: ActiveSession;
  readonly effectOwner: ShellEffectOwnerForward;
};

/** 📦️ Delivers an inline, stored, claimed or segmented media export as a download. */
async function deliverDownloadMediaExport({ segmentedDownloadAbortRef, isCurrentEffectOwner, documentTransferRef, scope, effect, baseSession, effectOwner }: DownloadMediaExportContext) {
  const { filename, mimeType, data, encoding } = effect.downloadMediaExport;
  let written = 0;
  const counting = (sink: Awaited<ReturnType<typeof shellSegmentedDownloadSinkFactory>>) => ({ ...sink, write: async (chunk: Uint8Array) => { written += chunk.byteLength; await sink.write(chunk); } });
  const encodingText = mediaExportEncodingText(encoding);
  if (mimeType === MESH_PARTS_MEDIA_TYPE) {
    const task = documentTransferRef.current.trackDocumentTransfer(filename, baseSession.pluginId, "documentExport");
    const signal = AbortSignal.any([task.signal, segmentedDownloadAbortRef.current.signal]);
    const assertCurrent = () => {
      if (!isCurrentEffectOwner(effectOwner)) throw new Error("segmented-download-owner-retired");
    };
    try {
      const { decodeMeshPartsV1, writeMeshPartsV1 } = await import("./🧊️mesh-parts/🟦️.ts");
      signal.throwIfAborted();
      assertCurrent();
      let text = data;
      if (encodingText?.startsWith(SEGMENTED_DOWNLOAD_MARKER_PREFIX)) {
        const plugin = effectOwner.plugin;
        const read = effectOwner.browserActor?.takeSegmentedDownloadChunk
          ?? (plugin === null ? undefined : (operationId: bigint) => plugin.takeSegmentedDownloadChunk(baseSession.instanceId, operationId));
        if (!read) throw new Error(`segmented-download-plugin-missing:${baseSession.pluginId}`);
        const chunks: Uint8Array[] = [];
        await drainSegmentedMediaExport(filename, mimeType, data, encodingText, async (operationId) => {
          assertCurrent();
          return read(operationId);
        }, {
          signal,
          sinkFactory: async () => ({ write: async (chunk: Uint8Array) => { chunks.push(chunk.slice()); }, close: async () => {}, abort: async () => {} }),
        });
        text = await new Blob(chunks as BlobPart[]).text();
      }
      const plan = decodeMeshPartsV1(text);
      const { revision } = plan;
      const signed = effectOwner.browserActor;
      const plugin = effectOwner.plugin;
      const query: CurrentByteReferenceQuery | undefined = signed ? signed.queryCurrentByteReference
        : plugin?.queryInstance ? async (payload, signal) => {
          const answer = await plugin.queryInstance?.(baseSession.instanceId, CURRENT_BYTE_REFERENCE_CAPABILITY, new TextEncoder().encode(payload), signal);
          return answer === undefined ? undefined : new TextDecoder("utf-8", { fatal: true }).decode(answer);
        } : undefined;
      if (revision !== undefined && !query) throw new Error("mesh-parts.owner-missing");
      const byteScope = revision === undefined ? undefined : await beginCurrentByteFileReadV1(query!, loadRetainedDownloadBlob, { signal, active: () => isCurrentEffectOwner(effectOwner) }, revision);
      const neutral = plan.format === "png" ? resolveWorldSurfacePaints(scope?.rootRef.current ?? undefined).mesh.neutral : undefined;
      const file = await writeMeshPartsV1(plan, {
        ...(neutral ? { paint: { surface: neutral.meshColor, edge: neutral.lineColor } } : {}),
        signal,
        progress: task.progress,
        read: async (url, signal) => {
          if (url.startsWith("semio-blob:")) {
            if (!byteScope) throw new Error("mesh-parts.owner-missing");
            return byteScope.read(url, DOCUMENT_ORIGINAL_MAXIMUM_BYTES);
          }
          let found: Blob | undefined;
          await deliverByteFileDownloadV1(url, "model/gltf-binary", {
            signal,
            progress: () => {},
            load: hash => loadRetainedDownloadBlob(hash, signal),
            deliver: (blob) => { found = blob; },
          });
          return new Uint8Array(await found!.arrayBuffer());
        },
      });
      if (byteScope) await byteScope.assertCurrent();
      assertCurrent();
      downloadMediaExportBlob(filename, file);
      written = file.size;
    } finally {
      task.finish();
    }
  } else if (encodingText === RETAINED_BYTE_RANGE_ENCODING) {
    const query = effectOwner.browserActor?.queryCurrentByteReference;
    if (!query) throw Error("retained-byte-range.owner-missing");
    const task = documentTransferRef.current.trackDocumentTransfer(filename, baseSession.pluginId, "documentExport");
    const signal = AbortSignal.any([task.signal, segmentedDownloadAbortRef.current.signal]);
    const active = () => isCurrentEffectOwner(effectOwner);
    try {
      written = await deliverRetainedByteRangeV1(filename, mimeType, data, {
        signal, active, progress: task.progress,
        beginRead: revision => beginCurrentByteFileReadV1(query, loadRetainedDownloadBlob, { signal, active }, revision),
        sinkFactory: shellSegmentedDownloadSinkFactory,
      });
    } finally { task.finish(); }
  } else if (encodingText === RETAINED_ZIP_ENCODING || mimeType === RETAINED_ZIP_PLAN_MEDIA_TYPE) {
    const signed = effectOwner.browserActor;
    const plugin = effectOwner.plugin;
    const active = () => isCurrentEffectOwner(effectOwner);
    const query: CurrentByteReferenceQuery | undefined = signed
      ? signed.queryCurrentByteReference
      : plugin?.queryInstance ? async (payload, signal) => {
        const answer = await plugin.queryInstance?.(baseSession.instanceId, CURRENT_BYTE_REFERENCE_CAPABILITY, new TextEncoder().encode(payload), signal);
        return answer === undefined ? undefined : new TextDecoder("utf-8", { fatal: true }).decode(answer);
      } : undefined;
    if (!query) throw new Error("retained-zip.owner-missing");
    const task = documentTransferRef.current.trackDocumentTransfer(filename, baseSession.pluginId, "documentExport");
    const signal = AbortSignal.any([task.signal, segmentedDownloadAbortRef.current.signal]);
    try {
      const delivery: Parameters<typeof deliverRetainedZipPlan>[3] = {
        signal, active, progress: task.progress,
        beginRead: revision => beginCurrentByteFileReadV1(query, loadRetainedDownloadBlob, { signal, active }, revision),
        sinkFactory: shellSegmentedDownloadSinkFactory,
      };
      if (mimeType === RETAINED_ZIP_PLAN_MEDIA_TYPE) {
        const takeChunk = signed?.takeSegmentedDownloadChunk
          ?? (plugin === null ? undefined : (operation: bigint) => plugin.takeSegmentedDownloadChunk(baseSession.instanceId, operation));
        if (!takeChunk) throw Error("retained-zip.owner-missing");
        written = await deliverSegmentedRetainedZipPlan(filename, data, encodingText, takeChunk, delivery);
      } else {
        written = await deliverRetainedZipPlan(filename, mimeType, data, delivery);
      }
    } finally { task.finish(); }
  } else if (encodingText?.startsWith(CLAIMED_DOWNLOAD_MARKER_PREFIX)) {
    const { source, maximumBytes } = claimedDownloadHandle(data, encodingText);
    const step = effectOwner.browserActor?.mountedDownloadStep;
    if (!step) throw new Error("claimed-download-owner-missing");
    const assertCurrent = () => {
      if (!isCurrentEffectOwner(effectOwner)) throw new Error("claimed-download-owner-retired");
    };
    assertCurrent();
    await drainClaimedDownload({
      source, maximumBytes, filename, mimeType, signal: segmentedDownloadAbortRef.current.signal,
      transport: { step: async (action, offset, length) => {
        assertCurrent();
        const reply = await step({ action, offset: offset.toString(), length, operationId: source.operation.toString(), generation: source.generation.toString() });
        assertCurrent();
        const chunk = reply.chunk;
        return {
          acknowledged: reply.acknowledged, sourceClosed: reply.sourceClosed,
          receipt: { operation: BigInt(reply.operationId), generation: BigInt(reply.generation) },
          ...(chunk === null ? {} : { chunk: { offset: BigInt(chunk.offset), bytes: chunk.bytes === null ? undefined : Uint8Array.from(chunk.bytes), outputClosed: chunk.outputClosed } }),
        };
      } },
      sinkFactory: async (name, type) => {
        const sink = await shellSegmentedDownloadSinkFactory(name, type);
        return { ...counting(sink), close: async () => { assertCurrent(); await sink.close(); } };
      },
    });
  } else if (encodingText?.startsWith(SEGMENTED_DOWNLOAD_MARKER_PREFIX)) {
    const plugin = effectOwner.plugin;
    const read = effectOwner.browserActor?.takeSegmentedDownloadChunk
      ?? (plugin === null ? undefined : (operationId: bigint) => plugin.takeSegmentedDownloadChunk(baseSession.instanceId, operationId));
    if (!read) throw new Error(`segmented-download-plugin-missing:${baseSession.pluginId}`);
    const assertCurrent = () => {
      if (!isCurrentEffectOwner(effectOwner)) throw new Error("segmented-download-owner-retired");
    };
    assertCurrent();
    await drainSegmentedMediaExport(filename, mimeType, data, encodingText, async (operationId) => {
      assertCurrent();
      const chunk = await read(operationId);
      assertCurrent();
      return chunk;
    }, {
      signal: segmentedDownloadAbortRef.current.signal,
      sinkFactory: async (name, type) => {
        const sink = await shellSegmentedDownloadSinkFactory(name, type);
        return { ...counting(sink), close: async () => { assertCurrent(); await sink.close(); } };
      },
    });
  } else if (encodingText === "base64" && data.length >= INLINE_BASE64_DOWNLOAD_THRESHOLD) {
    const task = documentTransferRef.current.trackDocumentTransfer(filename, baseSession.pluginId, "documentExport");
    const signal = AbortSignal.any([task.signal, segmentedDownloadAbortRef.current.signal]);
    try {
      written = await downloadInlineBase64V1(filename, mimeType, data, {
        signal,
        assertOwner: () => {
          if (!isCurrentEffectOwner(effectOwner)) throw new Error("inline-base64-download-owner-retired");
        },
        progress: task.progress,
        yieldToHost: () => hostContinuations.yieldContinuation(),
      });
    } finally { task.finish(); }
  } else {
    downloadMediaExport(filename, mimeType, data, encodingText);
    written = encodingText === "base64" ? Math.floor(data.length * 3 / 4) : new TextEncoder().encode(data).length;
  }
  return { filename, bytes: written };
}

/** 🎞️ Runs a video render export and announces its outcome. */
export function applyVideoRenderExportEffect({ catalog, uiLocaleRef, showTransientNoticeRef, effect, baseSession }: Pick<ShellCoreAfterSpawnedSession, "catalog" | "uiLocaleRef" | "showTransientNoticeRef"> & {
  readonly effect: Extract<Effect, Readonly<Record<"videoRenderExport", unknown>>>;
  readonly baseSession: ActiveSession;
}) {
  const { filename, program } = effect.videoRenderExport;
  const capabilities = catalog.plugins.find((target) => target.pluginId === baseSession.pluginId)?.capabilities ?? [];
  void runVideoRenderExportV1(
    { filename, owner: baseSession.pluginId, program, capabilities },
    {
      environment: browserVideoRenderEnvironmentV1(),
      deliver: (name, bytes) => downloadMediaExportBytes(name, "video/mp4", bytes),
      locale: () => uiLocaleRef.current,
      announce: (text) => showTransientNoticeRef.current(text, "info", "video-render-export.started"),
    },
  ).then(({ outcome, text }) => showTransientNoticeRef.current(text, outcome.status === "done" || outcome.status === "cancelled" ? "info" : "warning", `video-render-export.${outcome.status}`));
}

/** 🖼️ Runs image downloads as a visible cancellable host task. */
export async function applyIconRenderExportEffect({ effect, baseSession, notices, uiLocaleRef, showTransientNoticeRef, openWithPrompts, current }: Pick<ShellCoreAfterSpawnedSession, "uiLocaleRef" | "showTransientNoticeRef"> & {
  readonly openWithPrompts: Pick<OpenWithPromptHostV1, "request" | "snapshot">;
  readonly notices: readonly string[];
  readonly effect: Extract<Effect, Readonly<Record<"iconRenderExport", unknown>>>;
  readonly current: () => boolean;
  readonly baseSession: ActiveSession;
}) {
  await deliverIconExport(effect.iconRenderExport.items, {
    owner:baseSession.pluginId,
    locale:()=>uiLocaleRef.current,
    render:(request,signal,progress)=>renderIconExportRequest(request as unknown as Parameters<typeof renderIconExportRequest>[0],signal,progress),
    download:(file)=>downloadMediaExportBytes(file.filename,file.mimeType,file.bytes),
    current,
    copy: (png, svg, signal) => copyIconClipboardV1(png, svg, signal, current, () => uiLocaleRef.current, openWithPrompts),
    yieldToHost:()=>hostContinuations.yieldContinuation(),
    announce:(text,outcome,warning)=>showTransientNoticeRef.current(outcome==="done"?[text,...notices].join(" "):text,outcome==="failed"||(outcome==="done"&&(warning||notices.length>0))?"warning":"info",`icon-render-export.${outcome??"started"}`),
  });
}
