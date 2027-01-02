export type WorldMeshOutcome = "pending" | "failed" | "cancelled";
type MeshRetry = { readonly resetCache: () => void; readonly restart: () => void };

/** 🕸️ Reports committed mesh consumers for one World, grouped by outcome and source URL. */
export function createWorldMeshLoading() {
  const byOutcome = {
    pending: new Map<string, number>(),
    failed: new Map<string, number>(),
    cancelled: new Map<string, number>(),
  };
  const listeners = new Set<() => void>();
  const retries = new Map<string, Set<MeshRetry>>();
  const stops = new Set<() => void>();
  const resumes = new Set<() => void>();
  const controls = new Map<string, { owners: number; paused: boolean }>();
  let snapshot: Readonly<Record<WorldMeshOutcome, number> & { canCancel: boolean }> = {
    pending: 0, failed: 0, cancelled: 0, canCancel: false,
  };
  const notify = () => {
    snapshot = { pending: byOutcome.pending.size, failed: byOutcome.failed.size, cancelled: byOutcome.cancelled.size, canCancel: stops.size > 0 };
    listeners.forEach(listener => listener());
  };
  const subscribe = (listener: () => void) => {
    listeners.add(listener);
    return () => { listeners.delete(listener); };
  };
  const enter = (url: string, outcome: WorldMeshOutcome) => {
    const sources = byOutcome[outcome];
    const references = sources.get(url) ?? 0;
    sources.set(url, references + 1);
    if (!references) notify();
    let active = true;
    return () => {
      if (!active) return;
      active = false;
      const count = sources.get(url)!;
      if (count > 1) sources.set(url, count - 1);
      else {
        sources.delete(url);
        notify();
      }
    };
  };
  const offerRetry = (url: string, attempt: MeshRetry) => {
    const group = retries.get(url) ?? new Set<MeshRetry>();
    retries.set(url, group);
    group.add(attempt);
    return () => {
      group.delete(attempt);
      if (!group.size && retries.get(url) === group) retries.delete(url);
    };
  };
  const retryFailed = () => {
    const groups = [...retries.values()];
    retries.clear();
    for (const group of groups) {
      const current = [...group];
      current[0]?.resetCache();
      for (const attempt of current) attempt.restart();
    }
  };
  const offerAction = (action: "cancel" | "resume", apply: () => void) => {
    const group = action === "cancel" ? stops : resumes;
    group.add(apply);
    if (action === "cancel" && group.size === 1) notify();
    return () => {
      if (group.delete(apply) && action === "cancel" && group.size === 0) notify();
    };
  };
  const holdSource = (url: string) => {
    const control = controls.get(url) ?? { owners: 0, paused: false };
    controls.set(url, control);
    control.owners++;
    let active = true;
    return () => {
      if (!active) return;
      active = false;
      control.owners--;
      if (control.owners === 0) queueMicrotask(() => {
        if (control.owners === 0 && controls.get(url) === control) {
          controls.delete(url);
          if (control.paused) notify();
        }
      });
    };
  };
  return {
    enter, subscribe, offerRetry, retryFailed, offerAction, holdSource,
    sourcePaused: (url: string) => controls.get(url)?.paused ?? false,
    setSourcePaused(url: string, paused: boolean) {
      const control = controls.get(url);
      if (control === undefined || control.paused === paused) return;
      control.paused = paused;
      notify();
    },
    cancelPending: () => [...stops].forEach(stop => stop()),
    resumeCancelled: () => [...resumes].forEach(resume => resume()),
    getSnapshot: () => snapshot,
    pendingSources: () => byOutcome.pending.keys(),
  };
}

export type WorldMeshLoading = ReturnType<typeof createWorldMeshLoading>;
