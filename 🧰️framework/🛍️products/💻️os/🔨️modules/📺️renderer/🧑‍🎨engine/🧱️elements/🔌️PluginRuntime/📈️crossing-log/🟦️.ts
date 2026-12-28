/** 📈️ Crossing log: every worker crossing and every wait between two of them, with its reason and duration. Off unless
 * the measuring page sets `globalThis.__semioCrossingLog` to an array before it asks for work. */

export const CROSSING_LOG_CAPACITY_V1 = 4_096;

export type CrossingLogReasonV1 = "turn" | "lane" | "yield" | "pause";

export type CrossingLogRowV1 = Readonly<{ atMs: number; actorId: string; reason: CrossingLogReasonV1; ms: number; detail?: string }>;

const sink = (): CrossingLogRowV1[] | undefined => {
  const held = (globalThis as { __semioCrossingLog?: unknown }).__semioCrossingLog;
  return Array.isArray(held) ? held as CrossingLogRowV1[] : undefined;
};

/** ⏱️ Notes what ran or waited since `startedMs`; the oldest row leaves when the log is full. */
export function noteCrossingV1(actorId: string, reason: CrossingLogReasonV1, startedMs: number, detail?: () => string, now: number = performance.now()): void {
  const log = sink();
  if (log === undefined) return;
  if (log.length >= CROSSING_LOG_CAPACITY_V1) log.shift();
  log.push({ atMs: startedMs, actorId, reason, ms: now - startedMs, ...(detail === undefined ? {} : { detail: detail() }) });
}
