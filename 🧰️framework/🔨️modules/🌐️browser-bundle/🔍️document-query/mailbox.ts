import { parseBrowserDocumentQuery, sameBrowserDocumentQuery, type BrowserDocumentQueryOwner, type BrowserDocumentQueryRequest, type BrowserDocumentQueryCancel, type BrowserDocumentQueryResult } from "./🟦️.ts";

type Pending = { owner: BrowserDocumentQueryOwner; finish: (value: BrowserDocumentQueryResult | undefined) => void; timer: ReturnType<typeof setTimeout>; detach: () => void };

/** 📮️ Bounded, cancellable replies tied to the exact browser document lifetime. */
export class BrowserDocumentQueryMailbox {
  private readonly send: (request: BrowserDocumentQueryRequest | BrowserDocumentQueryCancel) => void;
  private readonly capacity: number;
  private readonly timeoutMs: number;
  private sequence = 0;
  private closed = false;
  private readonly pending = new Map<number, Pending>();

  constructor(send: (request: BrowserDocumentQueryRequest | BrowserDocumentQueryCancel) => void, capacity = 16, timeoutMs = 30_000) {
    this.send = send;
    this.capacity = capacity;
    this.timeoutMs = timeoutMs;
  }

  query(owner: BrowserDocumentQueryOwner, capability: string, payload: string, signal: AbortSignal): Promise<BrowserDocumentQueryResult | undefined> {
    if (this.closed || signal.aborted || this.pending.size >= this.capacity || this.sequence >= Number.MAX_SAFE_INTEGER) return Promise.resolve(undefined);
    const request = parseBrowserDocumentQuery({ kind: "browser-actor-document-query", owner, sequence: ++this.sequence, capability, payload });
    if (request.kind !== "browser-actor-document-query") return Promise.resolve(undefined);
    return new Promise(resolve => {
      const finish = (value: BrowserDocumentQueryResult | undefined) => { const current = this.pending.get(request.sequence); if (!current) return; this.pending.delete(request.sequence); clearTimeout(current.timer); current.detach(); resolve(value); };
      const cancel = () => { if (!this.pending.has(request.sequence)) return; try { this.send({ kind: "browser-actor-document-query-cancel", owner: request.owner, sequence: request.sequence }); } catch {} finally { finish(undefined); } };
      const timer = setTimeout(cancel, this.timeoutMs);
      signal.addEventListener("abort", cancel, { once: true });
      this.pending.set(request.sequence, { owner: request.owner, finish, timer, detach: () => signal.removeEventListener("abort", cancel) });
      if (signal.aborted) { cancel(); return; }
      try { this.send(request); } catch { finish(undefined); }
    });
  }

  settle(value: unknown): boolean {
    let answer: ReturnType<typeof parseBrowserDocumentQuery>;
    try { answer = parseBrowserDocumentQuery(value); } catch { return false; }
    if (answer.kind !== "browser-actor-document-query-result") return false;
    const pending = this.pending.get(answer.sequence);
    if (!pending || !sameBrowserDocumentQuery(pending.owner, answer.owner)) return false;
    pending.finish(answer); return true;
  }

  close(): void {
    if (this.closed) return;
    this.closed = true;
    for (const [sequence, pending] of this.pending) {
      try { this.send({ kind: "browser-actor-document-query-cancel", owner: pending.owner, sequence }); } catch {}
      pending.finish(undefined);
    }
  }
}
