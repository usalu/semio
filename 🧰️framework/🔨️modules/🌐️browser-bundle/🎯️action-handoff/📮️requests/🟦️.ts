/** 📮️ Bounded, in-order action replies owned by one displayed browser-actor lifetime. */
import type { ActionInvocation, CommandInvocation, UiIntent, PluginViewState } from "@semio-tech/framework";
import { BROWSER_ACTOR_OPERATION_COMPLETIONS_MAXIMUM, browserActorActionOwnerMatchesV1, isReplayableOriginalMediaCompleteV1, parseBrowserActorActionRequestV1, parseBrowserActorActionResultV1, parseBrowserActorClaimedDownloadOfferV1, parseBrowserActorOperationCompletionV1, type BrowserActorOperationCompletionV1, type BrowserActorPublicationReceiptV1, type BrowserActorClaimedDownloadOfferV1, type BrowserActorActionOwnerV1, type BrowserActorActionRequestV1, type BrowserActorActionResultV1, type BrowserActorMountedDownloadRequestV1, type BrowserActorMountedDownloadReceiptV1, type SignedOriginalMediaInput, type BrowserActorNaturalSourceStepV1 } from "../🟦️.ts";
import { createBrowserActorAppCommandRequestV1 } from "../🎛️command/🟦️.ts";
import { createBrowserActorUiIntentRequestV1 } from "../🧭️intent/🟦️.ts";
import { CommitWitnessReceiversV1 } from "../🧾️commit-witness/📥️receiver/🟦️.ts";

/** 🎟️ One issued action: its bytes, its waiter, and a completion timer that starts only when it is sent. */
type QueuedActionV1 = {
  readonly request: BrowserActorActionRequestV1;
  readonly resolve: (result: BrowserActorActionResultV1) => void;
  readonly reject: (error: Error) => void;
  timer: ReturnType<typeof setTimeout> | null;
  replayTimer?: ReturnType<typeof setTimeout>;
  completions?: BrowserActorOperationCompletionV1[];
};

type CompletionSlot = { reply: BrowserActorActionResultV1; completion?: BrowserActorOperationCompletionV1; receive?: (completion: BrowserActorOperationCompletionV1) => void };

type DownloadOfferReceiver = (offer: BrowserActorClaimedDownloadOfferV1) => void;
type DownloadOfferSlot = {
  reply: BrowserActorActionResultV1;
  receive?: DownloadOfferReceiver;
  offer?: BrowserActorClaimedDownloadOfferV1;
  delivered?: true;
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
  private reservable: BrowserActorActionRequestV1 | null = null;
  private witnessSent = new Set<number>();
  private readonly witnesses: CommitWitnessReceiversV1;
  private readonly downloads = new Map<number, DownloadOfferSlot>();
  private readonly completions = new Map<number, CompletionSlot>();
  private readonly publications = new WeakMap<BrowserActorActionResultV1, BrowserActorActionOwnerV1>();

  /** 🧮️ `capacity` bounds the requests WAITING behind the in-flight one; `timeoutMs` bounds each request from its send, not its issue. */
  private readonly sendPublication?: (receipt: BrowserActorPublicationReceiptV1) => boolean;
  private readonly send: (request: BrowserActorActionRequestV1) => void;
  private readonly timeoutMs: number;
  private readonly capacity: number;
  constructor(send: (request: BrowserActorActionRequestV1) => void, timeoutMs = 30_000, capacity = 32, cancelWitness?: (request: BrowserActorActionRequestV1) => void, sendPublication?: (receipt: BrowserActorPublicationReceiptV1) => boolean) {
    this.send = send;
    this.sendPublication = sendPublication;
    this.timeoutMs = timeoutMs;
    this.capacity = capacity;
    this.witnesses = new CommitWitnessReceiversV1(async bytes => Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", new Uint8Array(bytes))), value => value.toString(16).padStart(2, "0")).join(""), 8, timeoutMs, (request, complete) => {
      if (this.witnessSent.delete(request.actionSequence) && !complete) cancelWitness?.(request);
    });
    if (!Number.isSafeInteger(timeoutMs) || timeoutMs < 1 || timeoutMs > 300_000) throw new Error("browser-actor-action: invalid timeout");
    if (!Number.isSafeInteger(capacity) || capacity < 1 || capacity > 1_024) throw new Error("browser-actor-action: invalid capacity");
  }

  /** 🎯️ Captures an intent made on one rendered surface (the window or a panel body) before handing its immutable
   * bytes to the worker transport. */
  async dispatchIntent(owner: Omit<BrowserActorActionOwnerV1, "actionSequence">, surfaceKey: string, intent: UiIntent, publicationReceipt = false): Promise<BrowserActorActionResultV1> {
    return await this.dispatchRequest(actionSequence => {
      const request = createBrowserActorUiIntentRequestV1({ ...owner, actionSequence }, surfaceKey, intent);
      return publicationReceipt && this.sendPublication ? parseBrowserActorActionRequestV1({ ...request, publicationReceipt: true }) : request;
    });
  }

  /** 🎛️ Captures a complete catalog invocation and view state on the same in-order owner. */
  async dispatchCommand(owner: Omit<BrowserActorActionOwnerV1, "actionSequence">, invocation: ActionInvocation | CommandInvocation, viewState: PluginViewState, operationCompletion = false, publicationReceipt = false): Promise<BrowserActorActionResultV1> {
    return await this.dispatchRequest(actionSequence => {
      const request = createBrowserActorAppCommandRequestV1({ ...owner, actionSequence }, invocation, viewState);
      const publication = publicationReceipt && this.sendPublication;
      if (!operationCompletion && !publication) return request;
      return parseBrowserActorActionRequestV1({ ...request, ...(operationCompletion ? { operationCompletion: true } : {}), ...(publication ? { publicationReceipt: true } : {}) });
    });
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

  /** 📥️ Crosses one retained download step on the same in-order actor that published its handle. */
  async mountedDownloadStep(owner: Omit<BrowserActorActionOwnerV1, "actionSequence">, input: BrowserActorMountedDownloadRequestV1): Promise<BrowserActorMountedDownloadReceiptV1> {
    const result = await this.dispatchRequest(actionSequence => parseBrowserActorActionRequestV1({
      ...owner, actionSequence, kind: "browser-actor-action",
      payload: { kind: "mounted-download", ...input },
    }));
    if (result.mountedDownloadReceipt === undefined) throw new Error("mounted-download: receipt absent");
    return result.mountedDownloadReceipt;
  }

  /** 📥️ Crosses one Picker frame under this actor's ordered and authenticated owner. */
  async crossOriginalMedia(owner: Omit<BrowserActorActionOwnerV1, "actionSequence">, input: SignedOriginalMediaInput): Promise<BrowserActorActionResultV1> {
    return await this.dispatchRequest(actionSequence => parseBrowserActorActionRequestV1({ ...owner, actionSequence, kind: "browser-actor-action", payload: input }));
  }

  /** 📚️ Crosses one natural source step under this actor's ordered and authenticated owner. */
  async crossNaturalSource(owner: Omit<BrowserActorActionOwnerV1, "actionSequence">, step: BrowserActorNaturalSourceStepV1): Promise<BrowserActorActionResultV1> {
    return await this.dispatchRequest(actionSequence => parseBrowserActorActionRequestV1({ ...owner, actionSequence, kind: "browser-actor-action", payload: step }));
  }

  /** 📊️ Requests not yet settled: the waiting queue plus the one in flight. */
  pending(): number {
    return this.queue.length + (this.inFlight === null ? 0 : 1);
  }

  /** 🎟️ Reserves a witness only during the synchronous send of its exact command. */
  reserveCommitWitness(request: BrowserActorActionRequestV1) {
    if (this.reservable !== request) throw new Error("commit receiver: admission refused");
    return this.witnesses.reserve(request);
  }

  /** 📥️ Accepts a fragment for an authenticated started operation. */
  receiveCommitWitnessFragment(owner: BrowserActorActionOwnerV1, value: unknown): boolean {
    return this.witnesses.fragment(owner, value);
  }

  /** 🏁️ Verifies the terminal witness for an authenticated started operation. */
  receiveCommitWitnessTerminal(owner: BrowserActorActionOwnerV1, value: unknown): Promise<boolean> {
    return this.witnesses.terminal(owner, value);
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
      if (next.request.operationCompletion && this.completions.size >= BROWSER_ACTOR_OPERATION_COMPLETIONS_MAXIMUM) {
        next.reject(new Error("browser-actor-action: completion queue full"));
        continue;
      }
      this.inFlight = next;
      next.timer = setTimeout(() => this.expire(next), this.timeoutMs);
      try {
        let live = false;
        this.reservable = next.request;
        const subscriber = Reflect.get(globalThis, Symbol.for("semio.browser.actor.commit-witness.v1"));
        if (next.request.payload.kind === "app-command" && typeof subscriber === "function") subscriber(next.request, () => {
          const held = this.reserveCommitWitness(next.request);
          live = true;
          return { result: held.result, cancel: () => { live = false; held.cancel(); } };
        });
        const request = live ? { ...next.request, commitWitness: { version: 1 as const } } : next.request;
        if (live) this.witnessSent.add(request.actionSequence);
        if (this.timeoutMs > 1 && isReplayableOriginalMediaCompleteV1(request)) {
          next.replayTimer = setTimeout(() => {
            if (this.closed || this.inFlight !== next) return;
            try { this.send(request); } catch { return; }
          }, Math.min(1_500, Math.floor(this.timeoutMs / 2)));
        }
        this.send(request);
        this.reservable = null;
        return;
      } catch (error) {
        this.reservable = null;
        this.witnesses.cancel(next.request);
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
    this.witnesses.cancel(entry.request);
    entry.reject(new Error("browser-actor-action: completion unconfirmed"));
    this.pump();
  }

  /** 🧹️ Clears the in-flight slot and its timer without settling the waiter. */
  private retire(entry: QueuedActionV1): void {
    if (this.inFlight === entry) this.inFlight = null;
    if (entry.timer !== null) clearTimeout(entry.timer);
    if (entry.replayTimer !== undefined) clearTimeout(entry.replayTimer);
    entry.replayTimer = undefined;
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
      const mounted = result.mountedDownloadReceipt;
      if (payload.kind === "mounted-download") {
        if (mounted === undefined || mounted.operationId !== payload.operationId || mounted.generation !== payload.generation || mounted.offset !== payload.offset || mounted.action !== payload.action || mounted.length !== payload.length) return false;
      } else if (mounted !== undefined) return false;
      const media = result.originalMediaReceipt;
      if (payload.kind === "original-media") {
        if (media === undefined || media.operationId !== payload.issued.loan.operationId || media.phase !== payload.frame.phase || (payload.frame.phase === "page" ? media.pageIndex !== payload.frame.index : media.pageIndex !== undefined)) return false;
        if (media.preview !== undefined && (payload.frame.phase !== "complete" || payload.frame.preview !== true)) return false;
      } else if (media !== undefined) return false;
      if ((payload.kind === "natural-source") !== (result.naturalSourceReceipt !== undefined)) return false;
    }
    if (current.request.operationCompletion && result.reason === undefined && result.started !== undefined && result.started.operationId !== "0") {
      const completion = current.completions?.find(value => value.started.operationId === result.started!.operationId && value.started.generation === result.started!.generation);
      this.completions.set(result.actionSequence, { reply: result, completion });
    }
    if (result.started !== undefined && result.started.operationId !== "0") {
      if (this.downloads.size >= 64) this.downloads.delete(this.downloads.keys().next().value!);
      this.downloads.set(result.actionSequence, { reply: result });
    }
    if (current.request.publicationReceipt && result.reason === undefined) {
      const { actionSequence, activationGeneration, appChannelVersion, instanceId, scope, surfaceRevision, verifiedSurfaceId } = current.request;
      this.publications.set(result, { actionSequence, activationGeneration, appChannelVersion, instanceId, scope: { ...scope }, surfaceRevision, verifiedSurfaceId });
    }
    this.retire(current);
    this.witnesses.started(result);
    if (result.reason !== undefined) {
      const error = new Error(result.reason);
      authenticatedRejections.set(error, result.reason);
      current.reject(error);
    } else current.resolve(result);
    this.pump();
    return true;
  }

  /** 📰️ Acknowledges publication exactly once for a result owned by this mailbox. */
  acknowledgePublication(result: BrowserActorActionResultV1, status: BrowserActorPublicationReceiptV1["status"]): boolean {
    const owner = this.publications.get(result);
    if (this.closed || owner === undefined || this.sendPublication === undefined) return false;
    this.publications.delete(result);
    try { return this.sendPublication({ ...owner, kind: "browser-actor-publication-receipt", status }); }
    catch { return false; }
  }

  watchClaimedDownload(result: BrowserActorActionResultV1, receive: DownloadOfferReceiver): void {
    const slot = this.downloads.get(result.actionSequence);
    if (slot?.reply !== result || slot.receive !== undefined || slot.delivered) return;
    if (slot.offer === undefined) slot.receive = receive;
    else this.deliverClaimedDownload(slot, receive, slot.offer);
  }

  acceptClaimedDownload(value: unknown): boolean {
    let offer: BrowserActorClaimedDownloadOfferV1;
    try { offer = parseBrowserActorClaimedDownloadOfferV1(value); } catch { return false; }
    const slot = this.downloads.get(offer.actionSequence), started = slot?.reply.started;
    if (slot === undefined || started === undefined || slot.offer !== undefined || slot.delivered || !browserActorActionOwnerMatchesV1(slot.reply, offer) || started.operationId !== offer.started.operationId || started.generation !== offer.started.generation) return false;
    if (slot.receive === undefined) slot.offer = offer;
    else this.deliverClaimedDownload(slot, slot.receive, offer);
    return true;
  }

  private deliverClaimedDownload(slot: DownloadOfferSlot, receive: DownloadOfferReceiver, offer: BrowserActorClaimedDownloadOfferV1): void {
    slot.delivered = true;
    delete slot.offer;
    delete slot.receive;
    receive(offer);
  }

  /** 🏁️ Watches the operation acknowledged by this exact reply until delivery or cancellation. */
  watchOperationCompletion(result: BrowserActorActionResultV1, receive: (completion: BrowserActorOperationCompletionV1) => void): () => void {
    const slot = this.completions.get(result.actionSequence);
    if (slot?.reply !== result || slot.receive !== undefined) return () => {};
    if (slot.completion !== undefined) {
      this.completions.delete(result.actionSequence);
      receive(slot.completion);
    } else slot.receive = receive;
    return () => { this.releaseOperationCompletion(result); };
  }

  /** 🧹️ Releases one exact completion observation whose caller can no longer consume it. */
  releaseOperationCompletion(result: BrowserActorActionResultV1): boolean {
    return this.completions.get(result.actionSequence)?.reply === result && this.completions.delete(result.actionSequence);
  }

  /** 📩️ Accepts only an observed owner's matching terminal, including one arriving before its acknowledgement. */
  acceptOperationCompletion(value: unknown): boolean {
    if (this.closed) return false;
    let completion: BrowserActorOperationCompletionV1;
    try { completion = parseBrowserActorOperationCompletionV1(value); } catch { return false; }
    const slot = this.completions.get(completion.actionSequence);
    if (slot !== undefined) {
      const started = slot.reply.started;
      if (started === undefined || slot.completion !== undefined || !browserActorActionOwnerMatchesV1(slot.reply, completion) || started.operationId !== completion.started.operationId || started.generation !== completion.started.generation) return false;
      if (slot.receive === undefined) slot.completion = completion;
      else { this.completions.delete(completion.actionSequence); slot.receive(completion); }
      return true;
    }
    const current = this.inFlight;
    if (current === null || !current.request.operationCompletion || !browserActorActionOwnerMatchesV1(current.request, completion)) return false;
    const early = current.completions ??= [];
    if (early.length >= BROWSER_ACTOR_OPERATION_COMPLETIONS_MAXIMUM || early.some(item => item.started.operationId === completion.started.operationId && item.started.generation === completion.started.generation)) return false;
    early.push(completion);
    return true;
  }

  /** 🛑️ Refuses new work immediately and rejects the in-flight waiter and every queued one, once, without claiming guest completion. */
  close(reason: string): void {
    if (this.closed) return;
    this.closed = true;
    this.downloads.clear();
    this.completions.clear();
    this.witnesses.close();
    const waiters = this.inFlight === null ? this.queue.splice(0) : [this.inFlight, ...this.queue.splice(0)];
    this.inFlight = null;
    for (const waiter of waiters) {
      this.retire(waiter);
      waiter.reject(new Error(reason));
    }
  }
}
