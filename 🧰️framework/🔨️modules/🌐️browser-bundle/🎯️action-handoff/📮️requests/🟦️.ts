/** 📮️ Bounded, in-order action replies owned by one displayed browser-actor lifetime. */
import type { ActionInvocation, CommandInvocation, UiIntent, PluginViewState } from "@semio-tech/framework";
import { browserActorActionOwnerMatchesV1, parseBrowserActorActionRequestV1, parseBrowserActorActionResultV1, type BrowserActorActionOwnerV1, type BrowserActorActionRequestV1, type BrowserActorActionResultV1 } from "../🟦️.ts";
import { createBrowserActorAppCommandRequestV1 } from "../🎛️command/🟦️.ts";
import { createBrowserActorUiIntentRequestV1 } from "../🧭️intent/🟦️.ts";

/** 🎟️ One issued action: its bytes, its waiter, and a completion timer that starts only when it is sent. */
type QueuedActionV1 = {
  readonly request: BrowserActorActionRequestV1;
  readonly resolve: (result: BrowserActorActionResultV1) => void;
  readonly reject: (error: Error) => void;
  timer: ReturnType<typeof setTimeout> | null;
};

const authenticatedRejections = new WeakMap<Error, string>();
/** 🔏️ Returns the reason only for a validated rejection settled by this mailbox. */
export function browserActorAuthenticatedRejectionV1(error: unknown): string | undefined {
  return error instanceof Error ? authenticatedRejections.get(error) : undefined;
}

/** 🚦️ Why the mailbox path refused an input, in the shell's input-ledger refusal vocabulary (L1/L5). */
export type BrowserActorActionRefusalReasonV1 = "queue-full" | "owner-mismatch" | "dispatch-failed" | "not-applied" | "catching-up";

/** 🧭️ Maps a mailbox or worker rejection onto the refusal vocabulary; `null` for errors this transport did not author. A
 * refusal carrying its WHY is read by its prefix first — the actor's own admission refusal (`action-refused: …`) is
 * `dispatch-failed`, a guest refusal (`action-guest-refused: …`) is not this transport's (`null`) — so words inside the
 * carried fault ("queue full", "owner retired") never re-classify it. */
export function browserActorActionRefusalReasonV1(error: unknown): BrowserActorActionRefusalReasonV1 | null {
  const message = error instanceof Error ? error.message : typeof error === "string" ? error : null;
  if (message === null || /^action-guest-refused(: |$)/u.test(message)) return null;
  if (/^action-refused(: |$)/u.test(message)) return "dispatch-failed";
  if (message.includes("queue full")) return "queue-full";
  if (/action-catching-up/u.test(message)) return "catching-up";
  if (/action-owner-mismatch|action-busy|owner retired/u.test(message)) return "owner-mismatch";
  if (/action-state-unconfirmed/u.test(message)) return "not-applied";
  if (/mailbox closed|completion unconfirmed|action-refused|action-command-ingress-/u.test(message)) return "dispatch-failed";
  return null;
}

/** 🪪️ A bounded FIFO of intents: one in flight at a time, exact receipt matching, and synchronous retirement admission. */
export class BrowserActorActionMailboxV1 {
  private sequence = 0;
  private inFlight: QueuedActionV1 | null = null;
  private readonly queue: QueuedActionV1[] = [];
  private closed = false;

  /** 🧮️ `capacity` bounds the requests WAITING behind the in-flight one; `timeoutMs` bounds each request from its send, not its issue. */
  private readonly send: (request: BrowserActorActionRequestV1) => void;private readonly timeoutMs: number;private readonly capacity: number;
  constructor(send: (request: BrowserActorActionRequestV1) => void, timeoutMs = 30_000, capacity = 32) {
    this.send = send;
    this.timeoutMs = timeoutMs;
    this.capacity = capacity;
    if (!Number.isSafeInteger(timeoutMs) || timeoutMs < 1 || timeoutMs > 300_000) throw new Error("browser-actor-action: invalid timeout");
    if (!Number.isSafeInteger(capacity) || capacity < 1 || capacity > 1_024) throw new Error("browser-actor-action: invalid capacity");
  }

  /** 🎯️ Captures an intent made on one rendered surface (the window or a panel body) before handing its immutable
   * bytes to the worker transport. */
  async dispatchIntent(owner: Omit<BrowserActorActionOwnerV1, "actionSequence">, surfaceKey: string, intent: UiIntent): Promise<BrowserActorActionResultV1> {
    return await this.dispatchRequest(actionSequence => createBrowserActorUiIntentRequestV1({ ...owner, actionSequence }, surfaceKey, intent));
  }

  /** 🎛️ Captures a complete catalog invocation and view state on the same in-order owner. */
  async dispatchCommand(owner: Omit<BrowserActorActionOwnerV1, "actionSequence">, invocation: ActionInvocation | CommandInvocation, viewState: PluginViewState): Promise<BrowserActorActionResultV1> {
    return await this.dispatchRequest(actionSequence => createBrowserActorAppCommandRequestV1({ ...owner, actionSequence }, invocation, viewState));
  }

  /** 💾️ Takes the next page from one export lease on the same in-order actor. */
  async takeSegmentedDownloadChunk(owner: Omit<BrowserActorActionOwnerV1, "actionSequence">, operationId: bigint): Promise<Uint8Array | undefined> {
    const result = await this.dispatchRequest(actionSequence => parseBrowserActorActionRequestV1({
      ...owner, actionSequence, kind: "browser-actor-action",
      payload: { kind: "segmented-download", operationId: operationId.toString() },
    }));
    const chunk = result.downloadChunk?.bytes;
    return chunk == null ? undefined : Uint8Array.from(chunk);
  }

  /** 📊️ Requests not yet settled: the waiting queue plus the one in flight. */
  pending(): number {
    return this.queue.length + (this.inFlight === null ? 0 : 1);
  }

  /** 🎫️ Never throws: `closed` and `queue full` are typed rejections; the sequence is assigned at issue and the send happens in FIFO order. */
  private dispatchRequest(create: (actionSequence: number) => BrowserActorActionRequestV1): Promise<BrowserActorActionResultV1> {
    if (this.closed) return Promise.reject(new Error("browser-actor-action: mailbox closed"));
    if (this.queue.length >= this.capacity) return Promise.reject(new Error("browser-actor-action: queue full"));
    if (this.sequence === Number.MAX_SAFE_INTEGER) return Promise.reject(new Error("browser-actor-action: sequence exhausted"));
    let request: BrowserActorActionRequestV1;
    try {
      request = create(++this.sequence);
    } catch (error) {
      return Promise.reject(error instanceof Error ? error : new Error(String(error)));
    }
    return new Promise<BrowserActorActionResultV1>((resolve, reject) => {
      this.queue.push({ request, resolve, reject, timer: null });
      this.pump();
    });
  }

  /** 🚚️ Sends the head of the queue when nothing is in flight; a synchronous transport failure settles that request and moves on. */
  private pump(): void {
    while (!this.closed && this.inFlight === null) {
      const next = this.queue.shift();
      if (next === undefined) return;
      this.inFlight = next;
      next.timer = setTimeout(() => this.expire(next), this.timeoutMs);
      try {
        this.send(next.request);
        return;
      } catch (error) {
        if (this.inFlight !== next) return;
        this.retire(next);
        next.reject(error instanceof Error ? error : new Error(String(error)));
      }
    }
  }

  /** ⏱️ A send whose receipt never arrived settles alone; the queue behind it is not punished. */
  private expire(entry: QueuedActionV1): void {
    if (this.closed || this.inFlight !== entry) return;
    this.retire(entry);
    entry.reject(new Error("browser-actor-action: completion unconfirmed"));
    this.pump();
  }

  /** 🧹️ Clears the in-flight slot and its timer without settling the waiter. */
  private retire(entry: QueuedActionV1): void {
    if (this.inFlight === entry) this.inFlight = null;
    if (entry.timer !== null) clearTimeout(entry.timer);
    entry.timer = null;
  }

  /** 📬️ Foreign, stale, replayed, malformed, and queued-but-unsent dispositions cannot settle the in-flight request. */
  settle(value: unknown): boolean {
    if (this.closed || this.inFlight === null) return false;
    let result: BrowserActorActionResultV1;
    try {
      result = parseBrowserActorActionResultV1(value);
    } catch {
      return false;
    }
    const current = this.inFlight;
    if (!browserActorActionOwnerMatchesV1(current.request, result)) return false;
    if (result.outcome === "guest-applied") {
      const payload = current.request.payload;
      if (payload.kind === "segmented-download" ? result.downloadChunk?.operationId !== payload.operationId : result.downloadChunk !== undefined) return false;
    }
    this.retire(current);
    if (result.reason !== undefined) {
      const error = new Error(result.reason);
      authenticatedRejections.set(error, result.reason);
      current.reject(error);
    } else current.resolve(result);
    this.pump();
    return true;
  }

  /** 🛑️ Refuses new work immediately and rejects the in-flight waiter and every queued one, once, without claiming guest completion. */
  close(reason: string): void {
    if (this.closed) return;
    this.closed = true;
    const waiters = this.inFlight === null ? this.queue.splice(0) : [this.inFlight, ...this.queue.splice(0)];
    this.inFlight = null;
    for (const waiter of waiters) {
      if (waiter.timer !== null) clearTimeout(waiter.timer);
      waiter.timer = null;
      waiter.reject(new Error(reason));
    }
  }
}
