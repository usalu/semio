/** 🔀️ A per-plugin operation set that wakes waiters when its current owner releases. */
export class PluginOperationSetV1 extends Set<string> {
  private readonly waiters = new Map<string, Set<() => void>>();
  private readonly claims = new Map<string, symbol>();

  /** 🎟️ Claims one idle operation and releases it only while this exact claim owns it. */
  tryClaim(id: string): { current(): boolean; release(): void } | null {
    if (this.has(id)) return null;
    const token = Symbol();
    this.claims.set(id, token);
    super.add(id);
    return {
      current: () => this.claims.get(id) === token && this.has(id),
      release: () => { if (this.claims.get(id) === token) this.delete(id); },
    };
  }
  override delete(id: string): boolean {
    this.claims.delete(id);
    const removed = super.delete(id);
    if (removed) for (const wake of [...(this.waiters.get(id) ?? [])]) wake();
    return removed;
  }
  override clear(): void { for (const id of [...this]) this.delete(id); }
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
