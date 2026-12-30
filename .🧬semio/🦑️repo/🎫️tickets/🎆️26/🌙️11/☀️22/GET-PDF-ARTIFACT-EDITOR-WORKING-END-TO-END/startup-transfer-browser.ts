import type { BrowserContext, Page } from "playwright";
import { createTransferRequestGroups, summarizeTransfer, transferQueryKind } from "./startup-transfer.mjs";
import { observeChildTargets, type Lane } from "./worker-cdp.ts";

type Transfer = { path: string; method: string; queryKind: string; requestGroup: number | null; resourceGroup: number | null; startMs: number; durationMs: number | null; cacheKind: string; target: "page" | "worker"; status: number; wireBytes: number; cached: boolean; done: "pending" | "complete" | "redirected" | "failed" };

/** 📡️ Records Chromium's transfer lengths for the page and its dedicated workers without reading response bodies. */
export async function collectStartupTransfer(context: BrowserContext, page: Page, url: string) {
  const cdp = await context.newCDPSession(page);
  const parent = cdp as unknown as Lane;
  const origin = new URL(url).origin;
  const records: Transfer[] = [];
  const groups = createTransferRequestGroups();
  const resources = createTransferRequestGroups();
  const started = performance.now();
  const setups = new Set<Promise<void>>();
  const errors: string[] = [];
  let workerLanes = 0, dropped = 0;
  async function observe(lane: Lane, target: Transfer["target"]) {
    if (target === "worker") workerLanes++;
    const active = new Map<string, Transfer>();
    lane.on("Network.requestWillBeSent", event => {
      const current = active.get(event.requestId);
      if (current && event.redirectResponse) {
        current.status = event.redirectResponse.status;
        current.done = "redirected";
        active.delete(event.requestId);
      }
      const resource = new URL(event.request.url);
      if (resource.origin !== origin || !["http:", "https:"].includes(resource.protocol)) return;
      if (records.length >= 2048) { dropped++; return; }
      const method = event.request.method ?? "unknown";
      const requestGroup = method === "unknown" ? null : groups.identify(resource.pathname, method, resource.search);
      const entry: Transfer = { path: resource.pathname, method, queryKind: transferQueryKind(resource.search), requestGroup, resourceGroup: resources.identify(resource.pathname, "*", resource.search), startMs: performance.now() - started, durationMs: null, cacheKind: "unknown", target, status: 0, wireBytes: 0, cached: false, done: "pending" };
      active.set(event.requestId, entry);
      records.push(entry);
    });
    lane.on("Network.requestServedFromCache", event => {
      const entry = active.get(event.requestId);
      if (entry) { entry.cached = true; entry.cacheKind = "cache"; }
    });
    lane.on("Network.responseReceived", event => {
      const entry = active.get(event.requestId);
      if (!entry) return;
      entry.status = event.response.status;
      entry.cached ||= Boolean(event.response.fromDiskCache || event.response.fromServiceWorker || event.response.fromPrefetchCache);
      entry.cacheKind = event.response.fromServiceWorker ? "service-worker" : event.response.fromDiskCache ? "disk" : event.response.fromPrefetchCache ? "prefetch" : entry.cached ? "cache" : "network";
    });
    lane.on("Network.loadingFinished", event => {
      const entry = active.get(event.requestId);
      if (!entry) return;
      entry.wireBytes = event.encodedDataLength;
      entry.durationMs = performance.now() - started - entry.startMs;
      entry.done = "complete";
      active.delete(event.requestId);
    });
    lane.on("Network.loadingFailed", event => {
      const entry = active.get(event.requestId);
      if (!entry) return;
      entry.durationMs = performance.now() - started - entry.startMs;
      entry.done = "failed";
      active.delete(event.requestId);
    });
    await lane.send("Network.enable");
  }

  try {
    await observe(parent, "page");
    const workers = await observeChildTargets(parent, lane => observe(lane, "worker"), setups, errors);
    return {
      mark: () => ({
        ...summarizeTransfer(records),
        routes: records.map(({ path, method, queryKind, requestGroup, resourceGroup, startMs, durationMs, cacheKind, target, done, status, cached, wireBytes }) => ({ path, method, queryKind, requestGroup, resourceGroup, startMs, durationMs, cacheKind, target, done, status, cached, wireBytes })),
        workerLanes,
        dropped,
        errors: [...errors],
      }),
      async stop() {
        await Promise.all([...setups]);
        try { await workers.close(); }
        finally { groups.clear(); resources.clear(); await cdp.detach(); }
      },
    };
  } catch (error) {
    groups.clear(); resources.clear();
    await cdp.detach().catch(() => undefined);
    throw error;
  }
}
