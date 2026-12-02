import { DEV_STREAM_ROUTES } from "@semio-tech/framework/backbone";
import type { StreamMuxEndpointV1, StreamMuxSubscriptionV1 } from "@semio-tech/framework/io/stream-mux";

/** 🛣️ Requests one declared dev component through the page stream and honours cancellation. */
export function requestDevComponentV1(endpoint: StreamMuxEndpointV1, pluginId: string, signal: AbortSignal, progress: (done: number, total: number) => void): Promise<void> {
  return new Promise((resolve, reject) => {
    if (signal.aborted) { reject(signal.reason); return; }
    let subscription: StreamMuxSubscriptionV1 | undefined;
    let settled = false;
    const finish = (error?: unknown): void => {
      if (settled) return;
      settled = true;
      signal.removeEventListener("abort", cancel);
      subscription?.close();
      if (error === undefined) resolve(); else reject(error);
    };
    const cancel = (): void => finish(signal.reason ?? new Error("component activation cancelled"));
    signal.addEventListener("abort", cancel, { once: true });
    try {
      subscription = endpoint.open(DEV_STREAM_ROUTES.pluginActivation, pluginId, {
        progress: (done, total) => { if (total !== null) progress(done, total); },
        end: (reason, detail) => finish(reason === "done" ? undefined : new Error(detail || reason)),
      }, { signal });
      if (settled) subscription.close();
    } catch (error) { finish(error); }
  });
}

/** 🧩️ Keeps event-deferred host entries eligible even when the host registry lists them all. */
export function hostDemandCandidatesV1<T extends { readonly activationEvents?: readonly string[] }>(rows: readonly T[]): readonly T[] { return rows.filter(row => (row.activationEvents?.length ?? 0) > 0); }
