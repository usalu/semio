/** 🎟️ An exact-owner admission held until replacement has settled. */
export type SupersedeLeaseV1<T> = Readonly<{
  owner: T | null;
  current(): boolean | Promise<boolean>;
  release(): void | Promise<void>;
}>;

/** 🔀️ Serializes a scoped replacement; the lease provider owns the actual mutation barrier. */
export class SupersedeTransactionV1 {
  private busy = false;

  /** 🚪️ Holds the admission across approval and replacement, and always releases it. */
  async run<T, R>(port: Readonly<{
    signal: AbortSignal;
    acquire(signal: AbortSignal): Promise<SupersedeLeaseV1<T>>;
    approve(lease: SupersedeLeaseV1<T>, signal: AbortSignal): Promise<boolean>;
    replace(lease: SupersedeLeaseV1<T>, signal: AbortSignal): Promise<R>;
  }>): Promise<{ kind: "busy" | "aborted" | "refused" } | { kind: "completed"; value: R }> {
    if (this.busy) return { kind: "busy" };
    if (port.signal.aborted) return { kind: "aborted" };
    this.busy = true;
    try {
      const lease = await port.acquire(port.signal);
      try {
        if (port.signal.aborted) return { kind: "aborted" };
        if (!await lease.current()) return { kind: "refused" };
        if (port.signal.aborted) return { kind: "aborted" };
        const approved = await port.approve(lease, port.signal);
        if (port.signal.aborted) return { kind: "aborted" };
        if (!approved || !await lease.current()) return { kind: "refused" };
        if (port.signal.aborted) return { kind: "aborted" };
        return { kind: "completed", value: await port.replace(lease, port.signal) };
      } finally {
        await lease.release();
      }
    } finally {
      this.busy = false;
    }
  }
}
