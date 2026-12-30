/** 📤️ Connects completed actor-owned downloads to the page file door. */
import { drainSegmentedMediaExport } from "../../../../🧱️elements/📤️SegmentedDownload/🟦️.ts";
import type { WgpuPluginHandle } from "../../🐚️plugin-bridge/🧾️typed-operations-and-handle/🟦️.ts";
import { requestHostIo } from "../📦️assets-and-host-io/🟦️.ts";
import { bootAbort } from "../🧵️state/🟦️.ts";
import { requestFault } from "../🧯️close-and-fault/🟦️.ts";

const mounted = new WeakSet<WgpuPluginHandle>();
const active = new Set<Promise<void>>();

export async function settleWgpuDownloadDelivery(): Promise<void> {
  await Promise.allSettled([...active]);
}

export function attachWgpuDownloadDelivery(handle: WgpuPluginHandle): void {
  if (mounted.has(handle)) return;
  mounted.add(handle);
  const pending: { instanceId: number; operation: bigint; effect: { tag?: string; val?: unknown } }[] = [];
  const ready = new Set<number>();
  let pumping = false;
  const invoke = (request: object, bytes: Uint8Array | null = null) => requestHostIo(JSON.stringify(request), bytes);
  const pump = async () => {
    if (pumping) return;
    pumping = true;
    try {
      while ((pending.length || ready.size) && !bootAbort.signal.aborted) {
        if (!pending.length) {
          const instanceId = ready.values().next().value as number;
          ready.delete(instanceId);
          pending.push(...handle.takeWgpuDownloads(instanceId).map(download => ({ instanceId, ...download })));
          if (!pending.length) continue;
        }
        const item = pending[0]!;
        if (item.effect.tag !== "download-media-export" || !item.effect.val || typeof item.effect.val !== "object") throw new Error("wgpu-download.effect-invalid");
        const value = item.effect.val as { filename?: unknown; mimeType?: unknown; data?: unknown; encoding?: unknown };
        if (typeof value.filename !== "string" || typeof value.mimeType !== "string" || typeof value.data !== "string" || typeof value.encoding !== "string" || value.data !== String(item.operation)) throw new Error("wgpu-download.effect-invalid");
        let drained = false;
        await drainSegmentedMediaExport(value.filename, value.mimeType, value.data, value.encoding, async operation => {
          const chunk = await handle.takeSegmentedDownloadChunk(item.instanceId, operation);
          drained = chunk === undefined;
          return chunk;
        }, {
          signal: bootAbort.signal,
          sinkFactory: async (filename, mimeType) => {
            const token = Number(await invoke({ op: "segmented-download-begin", filename, mimeType }));
            if (!Number.isSafeInteger(token) || token <= 0) throw new Error("wgpu-download.token-invalid");
            return {
              write: async bytes => { await invoke({ op: "segmented-download-write", token }, bytes); },
              close: async () => { await invoke({ op: "segmented-download-close", token }); },
              abort: async () => { await invoke({ op: "segmented-download-abort", token }).catch(() => {}); },
            };
          },
        }).catch(async error => {
          if (!drained) {
            try { await handle.retireSegmentedDownload(item.instanceId, item.operation); }
            catch (retirement) { throw new AggregateError([error, retirement], "wgpu-download.retirement-failed"); }
          }
          throw error;
        });
        pending.shift();
      }
    } catch (error) {
      if (!bootAbort.signal.aborted) requestFault("wgpu-download-failed", error instanceof Error ? error.message : String(error));
    } finally { pumping = false; }
  };
  handle.subscribeWgpuDownloads(instanceId => {
    if (bootAbort.signal.aborted) return;
    if (!ready.has(instanceId) && ready.size >= 32) { requestFault("wgpu-download-capacity", "download owner queue is full"); return; }
    ready.add(instanceId);
    const task = pump();
    active.add(task);
    void task.finally(() => active.delete(task));
  });
}
