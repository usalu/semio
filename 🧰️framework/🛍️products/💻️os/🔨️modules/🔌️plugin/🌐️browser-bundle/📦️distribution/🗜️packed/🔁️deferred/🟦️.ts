import { isPackedDeferredLoadCommand } from "../📨️protocol/🟦️.ts";
import type { createPackedCoreLoaderV1, PackedLoadEvent, PackedLoadCode } from "../📥️loader/🟦️.ts";

/** 🔁️ Keeps one owned packed load pending across explicitly requested, scoped retries.
 * Self-contained on purpose: the generated shard worker embeds this function. */
export async function loadDeferredPackedCoreV1<Module>(loader: Pick<ReturnType<typeof createPackedCoreLoaderV1>, "load">, channelName: string, coreUrl: string, compile: (response: Response) => Promise<Module>, collected?: (bytes: Uint8Array) => Promise<Module>, owner?: AbortSignal): Promise<Module | null> {
  const channel = new BroadcastChannel(channelName), controller = new AbortController(), operationId = crypto.randomUUID();
  let attempt = 0, revision = 0, previousRetry: number | undefined, paused: ((action: "retry" | "cancel") => void) | undefined, terminal = false;
  let last: Pick<PackedLoadEvent, "file" | "loadedBytes" | "totalBytes" | "unpackedBytes" | "sizeBytes"> = { file: decodeURIComponent(new URL(coreUrl).pathname).slice(1), loadedBytes: 0, totalBytes: 0, unpackedBytes: 0, sizeBytes: 0 };
  const emit = (stage: string, code?: PackedLoadCode, part?: string) => {
    if (terminal) return;
    channel.postMessage({ kind: "deferred-load", operationId, attempt, revision: revision++, ...last, stage, ...(code === undefined ? {} : { code }), ...(part === undefined ? {} : { part }) });
    if (stage === "ready" || stage === "cancelled" || stage === "failed") terminal = true;
  };
  const abort = () => { controller.abort(Object.assign(new Error("packed-core.cancelled"), { code: "cancelled" })); const wake = paused; paused = undefined; wake?.("cancel"); };
  owner?.addEventListener("abort", abort, { once: true });
  if (owner?.aborted) abort();
  channel.onmessage = event => {
    const value = event.data;
    if (!isPackedDeferredLoadCommand(value) || value.operationId !== operationId) return;
    const current = value.attempt === attempt, racingCancel = value.action === "cancel" && previousRetry === value.attempt && attempt === value.attempt + 1;
    if (!current && !racingCancel) return;
    if (value.action === "cancel") { previousRetry = undefined; abort(); return; }
    const wake = paused;
    if (wake) { previousRetry = attempt; paused = undefined; wake("retry"); }
  };
  try {
    for (;;) {
      try {
        controller.signal.throwIfAborted();
        emit("loading");
        const result = await loader.load(coreUrl, compile, collected, controller.signal, event => {
          last = { file: event.file, loadedBytes: event.loadedBytes, totalBytes: event.totalBytes, unpackedBytes: event.unpackedBytes, sizeBytes: event.sizeBytes };
          if (event.stage === "loading" || event.stage === "unpacking" || event.stage === "preparing") emit(event.stage);
        });
        controller.signal.throwIfAborted();
        emit("ready");
        return result;
      } catch (error) {
        const code = (error as { code?: PackedLoadCode }).code;
        if (controller.signal.aborted || code === "cancelled") { emit("cancelled"); throw error; }
        if (code !== "network" && code !== "missing" && code !== "incomplete") { emit("failed", code ?? "compile", (error as { part?: string }).part); throw error; }
        const action = await new Promise<"retry" | "cancel">(resolve => { paused = resolve; emit("paused", code, (error as { part?: string }).part); if (controller.signal.aborted) abort(); });
        if (action === "cancel") { emit("cancelled"); throw Object.assign(new Error("packed-core.cancelled"), { code: "cancelled" }); }
        attempt++; revision = 0;
      }
    }
  } finally { owner?.removeEventListener("abort", abort); channel.close(); }
}
