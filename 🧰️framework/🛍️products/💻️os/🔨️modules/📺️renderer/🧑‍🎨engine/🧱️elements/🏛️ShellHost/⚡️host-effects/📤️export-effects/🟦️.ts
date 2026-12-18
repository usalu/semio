/** 📤️ The host effects that hand a document out: media downloads, video render and icon render exports.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | useApplyHostEffects}: each function is one effect arm of the `applyHostEffects` pass, moved verbatim. */
import { runIconExportBatch } from "../../../🖼️IconRenderHost/📤️export/🟦️.ts";
import { renderIconRequest } from "../../../🖼️IconRenderHost/🚚️request/🟦️.ts";
import { type Effect } from "@semio-tech/framework";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { downloadMediaExportBytes, downloadDataUrl, downloadMediaExport, mediaExportEncodingText, shellSegmentedDownloadSinkFactory } from "../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { drainSegmentedMediaExport, SEGMENTED_DOWNLOAD_MARKER_PREFIX } from "../../../📤️SegmentedDownload/🟦️.ts";
import { claimedDownloadHandle, CLAIMED_DOWNLOAD_MARKER_PREFIX, drainClaimedDownload } from "../../../📤️ClaimedDownload/🟦️.ts";
import { browserVideoRenderEnvironmentV1, runVideoRenderExportV1 } from "../../../🎥️VideoRenderHost/🟦️.ts";
import type { ShellCoreAfterSpawnedSession } from "../../🛫️spawned-session/🟦️.ts";
import type { ShellEffectOwnerForward } from "../../🧩️shell-core-state/🟦️.ts";

/** 💾️ Delivers an inline or segmented media export as a download. */
export async function applyDownloadMediaExportEffect({ segmentedDownloadAbortRef, isCurrentEffectOwner, effect, baseSession, effectOwner }: Pick<ShellCoreAfterSpawnedSession, "segmentedDownloadAbortRef" | "isCurrentEffectOwner"> & {
  readonly effect: Extract<Effect, Readonly<Record<"downloadMediaExport", unknown>>>;
  readonly baseSession: ActiveSession;
  readonly effectOwner: ShellEffectOwnerForward;
}) {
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
export async function applyIconRenderExportEffect({ effect, baseSession, uiLocaleRef, showTransientNoticeRef }: Pick<ShellCoreAfterSpawnedSession, "uiLocaleRef" | "showTransientNoticeRef"> & {
  readonly effect: Extract<Effect, Readonly<Record<"iconRenderExport", unknown>>>;
  readonly baseSession: ActiveSession;
}) {
  await runIconExportBatch(effect.iconRenderExport.items, {
    owner:baseSession.pluginId,
    locale:()=>uiLocaleRef.current,
    render:(request,signal)=>renderIconRequest(request as Parameters<typeof renderIconRequest>[0],signal),
    deliver:(filename,result)=>downloadDataUrl(filename,result.dataUrl),
    yieldToHost:()=>new Promise(resolve=>setTimeout(resolve,0)),
    announce:(text,outcome)=>showTransientNoticeRef.current(text,outcome==="failed"?"warning":"info",`icon-render-export.${outcome??"started"}`),
  });
}
