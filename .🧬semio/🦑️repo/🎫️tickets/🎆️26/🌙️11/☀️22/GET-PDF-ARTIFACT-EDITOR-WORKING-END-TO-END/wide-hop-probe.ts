import type { Page } from "playwright";

/** ⏱️ Aggregates bounded browser hop measures throughout a reload, even when the runtime clears its timing buffer. */
export async function installWideHopProbe(page: Page): Promise<void> {
  await page.addInitScript(() => {
    type Bin = { startMs: number; count: number; totalMs: number; maxMs: number; steps: number; drivePolls: number; maxDrivePolls: number; driveStops: Record<string, number>; commandBytes: number; patches: number };
    const host = globalThis as typeof globalThis & { wideHopSnapshot?: () => unknown };
    const bins = new Map<string, Bin>();
    let omitted = 0;
    const accept = (entries: PerformanceEntry[]) => {
      for (const entry of entries) {
        if (!/^(?:semio\.hop\.)(?:refresh\.turn|turn\.accept|patch\.install|worker\.guest)$/u.test(entry.name)) continue;
        const detail = (entry as PerformanceMeasure).detail as Record<string, unknown> | null;
        const startMs = Math.floor(entry.startTime / 10000) * 10000;
        const actor = String(detail?.actorId ?? "").slice(0, 80);
        const status = String(detail?.status ?? "").slice(0, 40);
        const key = JSON.stringify([startMs, entry.name, actor, status]);
        let bin = bins.get(key);
        if (!bin) {
          if (bins.size >= 720) { omitted++; continue; }
          bin = { startMs, count: 0, totalMs: 0, maxMs: 0, steps: 0, drivePolls: 0, maxDrivePolls: 0, driveStops: {}, commandBytes: 0, patches: 0 };
          bins.set(key, bin);
        }
        bin.count++;
        bin.totalMs += entry.duration;
        bin.maxMs = Math.max(bin.maxMs, entry.duration);
        if (entry.name === "semio.hop.worker.guest") {
          const polls = Number(detail?.drivePolls);
          if (Number.isSafeInteger(polls) && polls >= 0) {
            bin.drivePolls += polls;
            bin.maxDrivePolls = Math.max(bin.maxDrivePolls, polls);
          }
          const stop = String(detail?.driveStopped ?? "").slice(0, 40);
          if (stop) bin.driveStops[stop] = (bin.driveStops[stop] ?? 0) + 1;
        }
        for (const [field, source] of [["steps", "driveSteps"], ["commandBytes", "commandPageBytes"], ["patches", "patches"]] as const) {
          const value = Number(detail?.[source]);
          if (Number.isFinite(value) && value >= 0) bin[field] += value;
        }
      }
    };
    const observer = new PerformanceObserver(list => accept(list.getEntries()));
    observer.observe({ type: "measure", buffered: true });
    host.wideHopSnapshot = () => {
      accept(observer.takeRecords());
      return { nowMs: performance.now(), omitted, bins: [...bins].map(([key, value]) => ({ key: JSON.parse(key), ...value })) };
    };
  });
}

/** 📊️ Reads the page-local cumulative bins without resetting the observer. */
export async function snapshotWideHops(page: Page): Promise<unknown> {
  return page.evaluate(() => (globalThis as typeof globalThis & { wideHopSnapshot?: () => unknown }).wideHopSnapshot?.() ?? null);
}
