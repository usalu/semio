type TypedDownloadRetryEntry = { readonly origin: TypedDownloadOrigin; readonly port: TypedDownloadPort; phase: "retire" | "drive" };
type TypedDownloadRetryClock = Readonly<{ schedule: (delay: number, run: () => void) => unknown; cancel: (handle: unknown) => void }>;
const typedDownloadRetryClock: TypedDownloadRetryClock = {
  schedule: (delay, run) => { const timer = setTimeout(run, delay); (timer as unknown as { unref?: () => void }).unref?.(); return timer; },
  cancel: handle => clearTimeout(handle as ReturnType<typeof setTimeout>),
};

/** 🧹 Owns failed transfers across renders and retries bounded batches until transfer and wake or paid close. */
export class TypedDownloadRetirementOwner {
  private readonly pending = new Map<TypedDownloadRetryEntry, true>();
  private readonly byPort = new WeakMap<TypedDownloadPort, Map<string, TypedDownloadRetryEntry>>();
  private readonly closed = new WeakSet<TypedDownloadPort>();
  private running: Promise<void> | undefined;
  private timer: unknown;
  private delay = 50;
  constructor(private readonly clock: TypedDownloadRetryClock = typedDownloadRetryClock) {}
  private key(origin: TypedDownloadOrigin): string { return `${origin.receiver}/${origin.operation}/${origin.generation}/${origin.sequence}/${origin.attempt}`; }
  retain(origin: TypedDownloadOrigin, port: TypedDownloadPort): void {
    if (this.closed.has(port)) return;
    let entries = this.byPort.get(port);
    if (!entries) { entries = new Map(); this.byPort.set(port, entries); }
    const key = this.key(origin);
    if (!entries.has(key)) { const entry: TypedDownloadRetryEntry = { origin: Object.freeze({ ...origin }), port, phase: "retire" }; entries.set(key, entry); this.pending.set(entry, true); }
    this.schedule();
  }
  retainDrive(origin: TypedDownloadOrigin, port: TypedDownloadPort): void {
    this.retain(origin, port);
    const entry = this.byPort.get(port)?.get(this.key(origin));
    if (entry) entry.phase = "drive";
  }
  get size(): number { return this.pending.size; }
  /** 🧾 The caller supplies the exact port only after the paid native close has completed. */
  confirmNativeClose(port: TypedDownloadPort): void { this.closed.add(port); this.schedule(); }
  private remove(entry: TypedDownloadRetryEntry): void {
    this.pending.delete(entry);
    const entries = this.byPort.get(entry.port);
    entries?.delete(this.key(entry.origin));
    if (entries?.size === 0) this.byPort.delete(entry.port);
  }
  private schedule(): void {
    if (this.pending.size === 0 || this.running || this.timer !== undefined) return;
    this.timer = this.clock.schedule(this.delay, () => { this.timer = undefined; void this.retry(); });
  }
  retry(): Promise<void> {
    if (this.running) return this.running;
    if (this.timer !== undefined) { this.clock.cancel(this.timer); this.timer = undefined; }
    const run = async () => {
      let progress = false;
      const limit = Math.min(8, this.pending.size);
      for (let i = 0; i < limit && this.pending.size > 0; i++) {
        const entry = this.pending.keys().next().value!;
        if (this.closed.has(entry.port)) { this.remove(entry); progress = true; continue; }
        try {
          if (entry.phase === "retire") {
            const result = await entry.port.retire(entry.origin);
            if (this.closed.has(entry.port)) { this.remove(entry); progress = true; continue; }
            if (result === "accepted" || result === "unknown") { entry.phase = "drive"; progress = true; }
          }
          if (entry.phase === "drive") {
            await entry.port.drive();
            this.remove(entry); progress = true; continue;
          }
        } catch {}
        if (this.closed.has(entry.port)) { this.remove(entry); progress = true; continue; }
        this.pending.delete(entry); this.pending.set(entry, true);
      }
      this.delay = progress ? 50 : Math.min(this.delay * 2, 5000);
    };
    this.running = run().finally(() => { this.running = undefined; this.schedule(); });
    return this.running;
  }
}
