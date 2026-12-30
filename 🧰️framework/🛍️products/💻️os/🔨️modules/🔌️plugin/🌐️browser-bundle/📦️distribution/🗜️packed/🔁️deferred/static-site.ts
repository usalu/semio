import type { PackedLoadEvent } from "../📥️loader/🟦️.ts";

type StaticCoreTransfer = { response: Response; failure(): unknown; cancel(): void };
type StaticCoreRoutes = { open(url: URL, options: { recovery: "deferred"; signal: AbortSignal; report: (event: PackedLoadEvent) => void }): StaticCoreTransfer | undefined };

/** 🛰️ Adapts the pack-installed on-demand route to one retryable core transfer.
 * Self-contained on purpose: the generated shard worker embeds this function. */
export function createStaticSiteCoreLoaderV1(routes: StaticCoreRoutes) {
  return {
    async load<Module>(url: string, compile: (response: Response) => Promise<Module>, _collected?: (bytes: Uint8Array) => Promise<Module>, signal?: AbortSignal, report?: (event: PackedLoadEvent) => void): Promise<Module | null> {
      const owner = signal ?? new AbortController().signal;
      owner.throwIfAborted();
      const transfer = routes.open(new URL(url), { recovery: "deferred", signal: owner, report: report ?? (() => {}) });
      if (!transfer) return null;
      try { return await compile(transfer.response); }
      catch (error) {
        const failure = transfer.failure();
        transfer.cancel();
        if (owner.aborted) throw Object.assign(new Error("static-site.cancelled"), { code: "cancelled" });
        throw failure ?? Object.assign(new Error("static-site.compile", { cause: error }), { code: "compile" });
      }
    },
  };
}
