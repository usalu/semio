import schema from "../🧬️schema/🔣️.json" with { type: "json" };

export const WGPU_PLUGIN_STORE_WORKER_V1 = schema.$defs.Policy.const;

/** 👷️ Admits the exact service-worker script request for root scope. */
export function isWgpuPluginStoreWorkerRequestV1(method: string | undefined, url: string | undefined, serviceWorker: string | string[] | undefined): boolean {
  if (method !== "GET" || serviceWorker !== "script" || !url || url.includes("?") || url.includes("#")) return false;
  try { return decodeURIComponent(url) === WGPU_PLUGIN_STORE_WORKER_V1.scriptRoute; } catch { return false; }
}
