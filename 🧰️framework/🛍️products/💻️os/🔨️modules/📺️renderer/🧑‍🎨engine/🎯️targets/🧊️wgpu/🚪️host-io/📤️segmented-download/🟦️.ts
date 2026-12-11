/** 🚪️ Page-owned bounded stream sessions for the WGPU file door. */
import { admitSegmentedDownloadChunk, SEGMENTED_DOWNLOAD_CONTRACT } from "@semio-tech/framework/actor/shard-client";
import type { SegmentedDownloadSink, SegmentedDownloadSinkFactory } from "../../../../🧱️elements/📤️SegmentedDownload/🟦️.ts";

type DownloadSession = { sink?: SegmentedDownloadSink; bytes: number; pending?: Promise<unknown> };

export function createWgpuSegmentedDownloadDoor(factory: SegmentedDownloadSinkFactory) {
  const sessions = new Map<number, DownloadSession>();
  const retired = new Error("wgpu-segmented-download.retired");
  let sequence = 0;
  let retirement: Promise<void> | undefined;
  const entry = (token: number) => {
    const value = sessions.get(token);
    if (!value?.sink) throw retired;
    if (value.pending) throw new Error("wgpu-segmented-download.busy");
    return { value, sink: value.sink };
  };
  return {
    begin: async (filename: string, mimeType: string): Promise<number> => {
      if (retirement) throw retired;
      if (sessions.size >= 4) throw new Error("wgpu-segmented-download.capacity");
      const token = ++sequence;
      const value: DownloadSession = { bytes: 0 };
      sessions.set(token, value);
      try {
        const opening = Promise.resolve().then(() => factory(filename, mimeType));
        value.pending = opening;
        value.sink = await opening;
        if (retirement) throw retired;
        return token;
      } catch (error) { sessions.delete(token); throw error; }
      finally { value.pending = undefined; }
    },
    write: async (token: number, bytes: Uint8Array): Promise<void> => {
      const { value, sink } = entry(token);
      const chunk = admitSegmentedDownloadChunk(bytes);
      if (!chunk || value.bytes + chunk.byteLength > SEGMENTED_DOWNLOAD_CONTRACT.maximumTotalBytes) throw new Error("wgpu-segmented-download.capacity");
      value.pending = Promise.resolve().then(() => sink.write(chunk));
      try { await value.pending; value.bytes += chunk.byteLength; }
      finally { value.pending = undefined; }
    },
    close: async (token: number): Promise<void> => {
      const { sink } = entry(token);
      sessions.delete(token);
      try { await sink.close(); } catch (error) { await sink.abort(error); throw error; }
    },
    abort: async (token: number): Promise<void> => {
      const { sink } = entry(token);
      sessions.delete(token);
      await sink.abort(new Error("wgpu-segmented-download.cancelled"));
    },
    dispose: (): Promise<void> => {
      if (retirement) return retirement;
      const active = [...sessions.values()];
      sessions.clear();
      retirement = Promise.allSettled(active.map(async value => {
        await value.pending?.catch(() => {});
        await value.sink?.abort(retired);
      })).then(() => {});
      return retirement;
    },
  };
}
