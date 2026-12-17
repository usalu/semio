import { drainSegmentedMediaExport } from "../../../../🧱️elements/📤️SegmentedDownload/🟦️.ts";

export type WgpuSegmentedDownload = { readonly filename: string; readonly mimeType: string; readonly data: string; readonly encoding: string };
export type WgpuDownloadHostIo = (request: string, bytes: Uint8Array | null) => Promise<string>;

/** 📤️ Transfers bounded chunks under the completed operation’s instance authority. */
export async function deliverWgpuSegmentedDownload(instanceId: number, effect: WgpuSegmentedDownload, take: (operation: bigint) => Promise<Uint8Array | undefined>, host: WgpuDownloadHostIo, signal: AbortSignal): Promise<void> {
  const id = `${instanceId}/${effect.data}`;
  const send = (op: string, bytes: Uint8Array | null = null, extra: Record<string, unknown> = {}) => host(JSON.stringify({ op, id, ...extra }), bytes);
  await drainSegmentedMediaExport(effect.filename, effect.mimeType, effect.data, effect.encoding, take, { signal, sinkFactory: async (filename, mimeType) => {
    await send("download-stream-open", null, { filename, mimeType });
    return {
      write: async bytes => { await send("download-stream-write", bytes); },
      close: async () => { await send("download-stream-close"); },
      abort: async () => { await send("download-stream-abort"); },
    };
  } });
}
