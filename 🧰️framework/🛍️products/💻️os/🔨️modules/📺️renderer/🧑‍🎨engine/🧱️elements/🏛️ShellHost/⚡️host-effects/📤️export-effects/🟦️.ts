/** 📤️ The host effects that hand a document out: media downloads, video render and icon render exports.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | useApplyHostEffects}: each function is one effect arm of the `applyHostEffects` pass, moved verbatim. */
import { hostContinuations } from "@semio-tech/framework/async/continuation";
import { deliverIconExport, writeDrawingToClipboard } from "../../../🖼️IconRenderHost/📤️export/📬️delivery/🟦️.ts";
import { renderIconRequest } from "../../../🖼️IconRenderHost/🚚️request/🟦️.ts";
import { type Effect } from "@semio-tech/framework";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { downloadMediaExportBytes, downloadMediaExport, mediaExportEncodingText, shellSegmentedDownloadSinkFactory } from "../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { drainSegmentedMediaExport, SEGMENTED_DOWNLOAD_MARKER_PREFIX } from "../../../📤️SegmentedDownload/🟦️.ts";
import { claimedDownloadHandle, CLAIMED_DOWNLOAD_MARKER_PREFIX, drainClaimedDownload } from "../../../📤️ClaimedDownload/🟦️.ts";
import { browserVideoRenderEnvironmentV1, runVideoRenderExportV1 } from "../../../🎥️VideoRenderHost/🟦️.ts";
import { documentExportFailureNoticeV1, documentTransferNoticeCodeV1, documentTransferNoticeTextV1, type DocumentTransferNoticeV1 } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import type { ShellCoreAfterSpawnedSession } from "../../🛫️spawned-session/🟦️.ts";
import type { ShellEffectOwnerForward } from "../../🧩️shell-core-state/🟦️.ts";

/** 💾️ Delivers a media export as a download and answers the sentence that says so with the file name; a delivery that fails or is cancelled
 * is announced here and answers `null`. */
export async function applyDownloadMediaExportEffect(context: DownloadMediaExportContext & Pick<ShellCoreAfterSpawnedSession, "uiLocaleRef" | "showTransientNoticeRef">): Promise<string | null> {
  const { effect, effectOwner, isCurrentEffectOwner, segmentedDownloadAbortRef, uiLocaleRef, showTransientNoticeRef } = context;
  const text = (notice: DocumentTransferNoticeV1) => documentTransferNoticeTextV1(notice, effect.downloadMediaExport.filename, uiLocaleRef.current);
  try {
    await deliverDownloadMediaExport(context);
    return text("exported");
  } catch (error) {
    if (!isCurrentEffectOwner(effectOwner)) throw error;
    console.error("[DEBUG][media-export]", error);
    const notice = segmentedDownloadAbortRef.current.signal.aborted ? "export-cancelled" : documentExportFailureNoticeV1(error);
    showTransientNoticeRef.current(text(notice), "warning", documentTransferNoticeCodeV1(notice));
    return null;
  }
}

type DownloadMediaExportContext = Pick<ShellCoreAfterSpawnedSession, "segmentedDownloadAbortRef" | "isCurrentEffectOwner"> & {
  readonly effect: Extract<Effect, Readonly<Record<"downloadMediaExport", unknown>>>;
  readonly baseSession: ActiveSession;
  readonly effectOwner: ShellEffectOwnerForward;
};

/** 📦️ Delivers an inline, claimed or segmented media export as a download. */
async function deliverDownloadMediaExport({ segmentedDownloadAbortRef, isCurrentEffectOwner, effect, baseSession, effectOwner }: DownloadMediaExportContext) {
  const { filename, mimeType, data, encoding } = effect.downloadMediaExport;
  const encodingText = mediaExportEncodingText(encoding);
  if (encodingText?.startsWith(CLAIMED_DOWNLOAD_MARKER_PREFIX)) {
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
        return { ...sink, close: async () => { assertCurrent(); await sink.close(); } };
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
        return { ...sink, close: async () => { assertCurrent(); await sink.close(); } };
      },
    });
  } else {
    downloadMediaExport(filename, mimeType, data, encodingText);
  }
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
export async function applyIconRenderExportEffect({ effect, baseSession, notices, uiLocaleRef, showTransientNoticeRef }: Pick<ShellCoreAfterSpawnedSession, "uiLocaleRef" | "showTransientNoticeRef"> & {
  readonly notices: readonly string[];
  readonly effect: Extract<Effect, Readonly<Record<"iconRenderExport", unknown>>>;
  readonly baseSession: ActiveSession;
}) {
  await deliverIconExport(effect.iconRenderExport.items, {
    owner:baseSession.pluginId,
    locale:()=>uiLocaleRef.current,
    render:(request,signal)=>renderIconRequest(request as unknown as Parameters<typeof renderIconRequest>[0],signal),
    download:(file)=>downloadMediaExportBytes(file.filename,file.mimeType,file.bytes),
    copy:writeDrawingToClipboard,
    yieldToHost:()=>hostContinuations.yieldContinuation(),
    announce:(text,outcome)=>showTransientNoticeRef.current(outcome==="done"?[text,...notices].join(" "):text,outcome==="failed"||(outcome==="done"&&notices.length>0)?"warning":"info",`icon-render-export.${outcome??"started"}`),
  });
}
