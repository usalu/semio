/** 🔍️ Identifies a draft within its document lifetime and publication. */
export interface DraftPreviewRequest {
  owner: object;
  target: string;
  revision: string;
  draft: string;
}

type Pending<T> = { request: DraftPreviewRequest; publish: (result: T) => void; sequence: number };

/** 🧮️ Serializes queries and retains only the latest unpublished draft. */
export class DraftPreviewLane<T> {
  private readonly query: (request: DraftPreviewRequest, signal: AbortSignal) => Promise<T>;
  private sequence = 0;
  private running: AbortController | null = null;
  private pending: Pending<T> | null = null;

  constructor(query: (request: DraftPreviewRequest, signal: AbortSignal) => Promise<T>) {
    this.query = query;
  }

  request(request: DraftPreviewRequest, publish: (result: T) => void): void {
    this.pending = { request, publish, sequence: ++this.sequence };
    this.running?.abort();
    this.drain();
  }

  cancel(): void {
    ++this.sequence;
    this.pending = null;
    this.running?.abort();
  }

  private drain(): void {
    if (this.running || !this.pending) return;
    const pending = this.pending;
    this.pending = null;
    const controller = new AbortController();
    this.running = controller;
    Promise.resolve().then(() => controller.signal.aborted ? undefined : this.query(pending.request, controller.signal)).then(result => {
      if (result !== undefined && !controller.signal.aborted && pending.sequence === this.sequence) pending.publish(result);
    }).catch(() => {}).finally(() => {
      this.running = null;
      this.drain();
    });
  }
}
