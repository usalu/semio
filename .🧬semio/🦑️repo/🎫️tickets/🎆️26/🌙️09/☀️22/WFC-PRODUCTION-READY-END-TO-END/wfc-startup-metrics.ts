/** 📏️ Bounded request and page timing through the moment the caller observes readiness. */
import type { BrowserContext, Page, Request } from "playwright";

/** 🚦️ Uncaught page errors make a startup observation unsuccessful. */
export function startupPhaseSucceeded(errors: readonly string[]): boolean {
  return errors.length === 0;
}

export function startStartupMeasure(context: BrowserContext, origin: string) {
  const started = performance.now(), pending: Promise<void>[] = [];
  const rows: { url: string; kind: string; firstParty: boolean; endMs: number; bodyBytes: number | null; serviceWorker: boolean | null }[] = [];
  const active = new Set<Request>();
  let dropped = 0;
  const include = (request: Request) => { try { return /^https?:$/.test(new URL(request.url()).protocol); } catch { return false; } };
  const begin = (request: Request) => { if (include(request)) active.add(request); };
  const finish = (request: Request) => {
    if (!include(request)) return;
    active.delete(request);
    if (rows.length >= 4096) { dropped++; return; }
    const row = { url: request.url(), kind: request.resourceType(), firstParty: new URL(request.url()).origin === origin, endMs: performance.now() - started, bodyBytes: null as number | null, serviceWorker: null as boolean | null };
    rows.push(row);
    pending.push(Promise.all([request.sizes(), request.response()]).then(([size, response]) => {
      if (Number.isSafeInteger(size.responseBodySize) && size.responseBodySize >= 0) row.bodyBytes = size.responseBodySize;
      row.serviceWorker = response?.fromServiceWorker() ?? null;
    }, () => {}));
  };
  const fail = (request: Request) => { active.delete(request); };
  context.on("request", begin); context.on("requestfinished", finish); context.on("requestfailed", fail);
  return async (page: Page) => {
    const readyMs = performance.now() - started, pendingAtReady = active.size;
    context.off("request", begin); context.off("requestfinished", finish); context.off("requestfailed", fail);
    const timing = page.evaluate(() => {
      const nav = performance.getEntriesByType("navigation")[0] as PerformanceNavigationTiming | undefined;
      const resources = performance.getEntriesByType("resource") as PerformanceResourceTiming[];
      return { sampledAt: performance.now(), navigation: nav ? { type: nav.type, responseStart: nav.responseStart, domInteractive: nav.domInteractive, domContentLoadedEventEnd: nav.domContentLoadedEventEnd, loadEventEnd: nav.loadEventEnd, transferSize: nav.transferSize, encodedBodySize: nav.encodedBodySize, decodedBodySize: nav.decodedBodySize } : null, resources: resources.map(r => ({ name: r.name, initiatorType: r.initiatorType, startTime: r.startTime, responseEnd: r.responseEnd, transferSize: r.transferSize, encodedBodySize: r.encodedBodySize, decodedBodySize: r.decodedBodySize })) };
    });
    let timer: ReturnType<typeof setTimeout> | undefined;
    await Promise.race([Promise.all(pending), new Promise<void>(resolve => { timer = setTimeout(resolve, 2000); })]);
    if (timer) clearTimeout(timer);
    const windowTiming = await timing;
    const responses = rows.map(row => ({ ...row })).sort((a,b) => (b.bodyBytes ?? -1) - (a.bodyBytes ?? -1));
    const responseBodiesByType: Record<string, number> = {};
    for (const row of responses) responseBodiesByType[row.kind] = (responseBodiesByType[row.kind] ?? 0) + (row.bodyBytes ?? 0);
    return { readyMs, pendingAtReady, completedRequests: responses.length, unavailableSizes: responses.filter(row => row.bodyBytes === null).length, dropped, completedResponseBodyBytes: responses.reduce((sum, row) => sum + (row.bodyBytes ?? 0), 0), responseBodiesByType, responses, windowTiming };
  };
}
