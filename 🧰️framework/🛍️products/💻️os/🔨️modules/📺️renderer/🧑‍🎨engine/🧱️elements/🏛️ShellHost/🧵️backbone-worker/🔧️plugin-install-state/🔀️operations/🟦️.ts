/** 🔀️ A per-plugin operation set that wakes waiters when its current owner releases. */
export class PluginOperationSetV1 extends Set<string> {
  private readonly waiters = new Map<string, Set<() => void>>();
  override delete(id: string): boolean {
    const removed = super.delete(id);
    if (removed) for (const wake of [...(this.waiters.get(id) ?? [])]) wake();
    return removed;
  }
  waitForRelease(id: string, signal: AbortSignal): Promise<void> {
    return new Promise((resolve, reject) => {
      if (signal.aborted) { reject(signal.reason); return; }
      if (!this.has(id)) { resolve(); return; }
      const rows = this.waiters.get(id) ?? new Set<() => void>();
      this.waiters.set(id, rows);
      const cleanup = (): void => { rows.delete(done); if (rows.size === 0) this.waiters.delete(id); signal.removeEventListener("abort", cancel); };
      const done = (): void => { cleanup(); resolve(); };
      const cancel = (): void => { cleanup(); reject(signal.reason); };
      rows.add(done); signal.addEventListener("abort", cancel, { once: true });
    });
  }
}
