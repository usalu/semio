/** 📮️ Bounded, ordered return of exact original receipts. */
export class OriginalReceiptQueue<T> {
  static readonly batchLimit = 16;
  static readonly capacity = 32;
  #queued: T[] = [];
  #inflight: T[] = [];
  #active: Promise<void> | undefined;
  #failure: unknown;
  #wake: (() => void) | undefined;
  #blocked = false;
  readonly send: (receipts: readonly T[]) => Promise<void>;
  constructor(send: (receipts: readonly T[]) => Promise<void>) {this.send=send;}
  get pending(): number { return this.#queued.length + this.#inflight.length; }
  get ready(): boolean { const ready = this.#failure !== undefined || this.pending < OriginalReceiptQueue.capacity; if (!ready) this.#blocked = true; return ready; }
  get failure(): unknown { return this.#failure; }
  setWake(wake: () => void): void { this.#wake = wake; }
  enqueue(receipt: T): void {
    if (this.#failure !== undefined || !this.ready) throw Error("original-receipts.held");
    this.#queued.push(receipt);
    queueMicrotask(() => this.#pump());
  }
  #pump(): void {
    if (this.#active || this.#failure !== undefined || this.#queued.length === 0) return;
    this.#inflight = this.#queued.splice(0, OriginalReceiptQueue.batchLimit);
    this.#active = Promise.resolve().then(() => this.send(this.#inflight)).then(() => {
      this.#inflight = [];
    }, (failure) => { this.#failure = failure ?? Error("original-receipts.refused"); }).then(() => {
      this.#active = undefined;
      if (this.#blocked || this.#failure !== undefined) { this.#blocked = false; this.#wake?.(); }
      this.#pump();
    });
  }
  async drain(): Promise<void> {
    while (this.pending > 0) {
      if (this.#failure !== undefined) throw this.#failure;
      this.#pump();
      await this.#active;
    }
    if (this.#failure !== undefined) throw this.#failure;
  }
}
