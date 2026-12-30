/** ⏱️ Bounded, opt-in wall-time aggregates for the ticket's folder guest diagnostic. */
const phases = new Set(["activation", "begin", "page", "finish", "publish", "cancel", "poll", "ack", "read", "drain", "other"]);
const metrics = new Set(["queue", "lane", "poll", "settlement", "dispatch", "pause", "other"]);
const noop = () => {};
type Row = { phase: string; metric: string; count: number; totalMs: number; maxMs: number };

/** 📊️ Aggregates only fixed labels, counts and elapsed wall times; disabled collection never reads the clock. */
export function createRestoreHostTiming(enabled: boolean, now: () => number = () => performance.now()) {
  const rows = new Map<string, Row>();
  return {
    start(phase: string, metric: string): () => void {
      if (!enabled) return noop;
      const p = phases.has(phase) ? phase : "other", m = metrics.has(metric) ? metric : "other";
      const start = now();
      let ended = false;
      return () => {
        if (ended) return;
        ended = true;
        const elapsed = Math.max(0, now() - start), key = `${p}:${m}`;
        const row = rows.get(key) ?? { phase: p, metric: m, count: 0, totalMs: 0, maxMs: 0 };
        row.count += 1;
        row.totalMs += elapsed;
        row.maxMs = Math.max(row.maxMs, elapsed);
        rows.set(key, row);
      };
    },
    snapshot(): Row[] { return [...rows.values()].map((row) => ({ ...row })); },
  };
}
