export interface HeldReadLease {
  readonly signal: AbortSignal;
  current(): boolean;
}

export interface HeldReadIngress {
  enqueue<T>(actor: string, run: () => Promise<T>): Promise<T>;
}

export class HeldReadOwner<T> {
  private readonly pending = new Map<string, AbortController>();
  constructor(private readonly ingress: HeldReadIngress, private readonly failed: (error: unknown) => void) {}
  start(actor: string, lease: HeldReadLease, read: (signal: AbortSignal) => Promise<T>, deliver: (value: T) => Promise<void>): boolean {
    if (this.pending.has(actor) || !lease.current() || lease.signal.aborted) return false;
    const token = new AbortController();
    const signal = AbortSignal.any([token.signal, lease.signal]);
    this.pending.set(actor, token);
    void Promise.resolve().then(() => { signal.throwIfAborted(); if (!lease.current()) throw new Error("snapshot.scope.retired"); return read(signal); }).then(value => {
      if (!lease.current() || signal.aborted) return;
      return this.ingress.enqueue(actor, async () => {
        if (this.pending.get(actor) !== token || !lease.current() || signal.aborted) return;
        this.pending.delete(actor);
        await deliver(value);
      });
    }).catch(error => { if (!signal.aborted && lease.current()) this.failed(error); }).finally(() => {
      if (this.pending.get(actor) === token) this.pending.delete(actor);
    });
    return true;
  }
  retire(actor: string): void { this.pending.get(actor)?.abort(); }
  has(actor: string): boolean { return this.pending.has(actor); }
}
