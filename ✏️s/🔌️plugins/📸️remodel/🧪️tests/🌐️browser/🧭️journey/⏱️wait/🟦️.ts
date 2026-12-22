export const REMODEL_RECONSTRUCTION_WAIT_MS = 900_000;
export const REMODEL_FINALIZATION_WAIT_MS = 600_000;

/** 🚦️ The framework ToolRun status line by state: it opens with the localized state label. */
export const REMODEL_RUN_STATE_V1 = {
  started: /^(?:Starting|Wird gestartet|Running|Läuft)(?![\p{L}])/u,
  running: /^(?:Running|Läuft)(?![\p{L}])/u,
  paused: /^(?:Paused|Pausiert)(?![\p{L}])/u,
  resumed: /^(?:Running|Läuft|Complete|Fertig)(?![\p{L}])/u,
  complete: /^(?:Complete|Fertig)(?![\p{L}])/u,
  finalized: /^(?:Finalized|Abgeschlossen)(?![\p{L}])/u,
  aborted: /^(?:Aborted|Abgebrochen)(?![\p{L}])/u,
} as const;

/** ⏱️ Observes one bounded, cancellable run without treating an unrelated run as completion. */
export async function waitRemodelRunV1<T>(options: { observe: () => Promise<T>; matches: (value: T) => boolean; signal: AbortSignal; timeoutMs: number; now?: () => number; sleep?: (ms: number) => Promise<void>; onObservation?: (value: T, elapsedMs: number) => void }): Promise<{ value: T; matched: boolean; elapsedMs: number }> {
  const { observe, matches, signal, timeoutMs, onObservation } = options;
  const now = options.now ?? (() => performance.now());
  const sleep = options.sleep ?? ((ms: number) => new Promise<void>((resolve, reject) => {
    const abort = () => { clearTimeout(timer); reject(signal.reason); };
    const timer = setTimeout(() => { signal.removeEventListener("abort", abort); resolve(); }, ms);
    signal.addEventListener("abort", abort, { once: true });
    if (signal.aborted) abort();
  }));
  const start = now();
  for (;;) {
    signal.throwIfAborted();
    const value = await observe();
    signal.throwIfAborted();
    const elapsedMs = Math.max(0, now() - start), matched = elapsedMs <= timeoutMs && matches(value);
    onObservation?.(value, elapsedMs);
    if (matched || elapsedMs >= timeoutMs) return { value, matched, elapsedMs };
    await sleep(Math.min(500, timeoutMs - elapsedMs));
  }
}
