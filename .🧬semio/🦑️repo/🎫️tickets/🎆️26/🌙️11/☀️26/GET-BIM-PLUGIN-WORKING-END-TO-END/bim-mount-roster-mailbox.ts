import type { MountTransition } from "./bim-mount-ingress";

type BoundMount = Readonly<{
  scope: Readonly<{ spaceId: string; documentId: string }>;
  clientInstanceId: string;
  activationGeneration: string;
  transition: MountTransition;
}>;
export type MountWorkerRequest = BoundMount & Readonly<{ kind: "browser-actor-mount-transition" }>;
export type MountWorkerAcknowledgment = BoundMount & Readonly<{ kind: "browser-actor-mount-transition-ack" }>;
export type MountWorkerRejection = BoundMount & Readonly<{ kind: "browser-actor-mount-transition-rejected"; outcome: "roster-not-ready" | "owner-invalid" }>;
export class MountWorkerAdmissionError extends Error {
  constructor(readonly outcome: MountWorkerRejection["outcome"]) { super(outcome); }
}
type Pending = Readonly<{ acknowledge(): boolean; rejected(outcome: MountWorkerRejection["outcome"]): boolean; reject(reason: unknown): void }>;

/** 🧷️ Identifies a complete mount transition within a Worker activation. */
function keyFor({ scope, clientInstanceId, activationGeneration, transition }: BoundMount): string {
  const { session, sequence, type, windowId, kind, incarnation } = transition;
  return JSON.stringify([scope.spaceId, scope.documentId, clientInstanceId, activationGeneration, session, sequence, type, windowId, kind, incarnation]);
}

/** 📮️ Reconciles exact Worker responses and bounds explicitly temporary roster retries. */
export class MountWorkerMailbox {
  private readonly workers = new WeakMap<object, Map<string, Pending>>();
  async send(worker: object, raw: MountWorkerRequest, post: (request: MountWorkerRequest) => void, isCurrent: () => boolean, signal: AbortSignal): Promise<MountTransition> {
    signal.throwIfAborted();
    const retired = () => Error("Worker activation no longer owns this mount");
    if (!isCurrent()) throw retired();
    const request: MountWorkerRequest = Object.freeze({ ...raw, scope: Object.freeze({ ...raw.scope }), transition: Object.freeze({ ...raw.transition }) });
    let deliveries = this.workers.get(worker);
    if (!deliveries) { deliveries = new Map(); this.workers.set(worker, deliveries); }
    const key = keyFor(request);
    if (deliveries.has(key)) throw Error("Mount delivery already pending");
    const pending = deliveries;
    return new Promise((resolve, reject) => {
      let timer: ReturnType<typeof setTimeout> | null = null, attempts = 0, finished = false;
      const finish = () => {
        if (finished) return false;
        finished = true;
        if (timer !== null) clearTimeout(timer);
        signal.removeEventListener("abort", abort);
        pending.delete(key);
        return true;
      };
      const fail = (reason: unknown) => { if (finish()) reject(reason); };
      const abort = () => fail(signal.reason);
      const send = () => {
        timer = null;
        if (!isCurrent()) { fail(retired()); return; }
        if (finished || signal.aborted) { fail(signal.reason); return; }
        attempts++;
        try { post(request); } catch (error) { fail(error); }
      };
      pending.set(key, {
        acknowledge() {
          if (!isCurrent()) { fail(retired()); return false; }
          if (!finish()) return false;
          resolve(request.transition);
          return true;
        },
        rejected(outcome) {
          if (!isCurrent()) { fail(retired()); return false; }
          if (outcome === "owner-invalid") { fail(new MountWorkerAdmissionError(outcome)); return true; }
          if (timer !== null) return false;
          if (attempts >= 4) { fail(new MountWorkerAdmissionError(outcome)); return true; }
          timer = setTimeout(send, 100);
          return true;
        },
        reject: fail,
      });
      signal.addEventListener("abort", abort, { once: true });
      if (signal.aborted) abort(); else send();
    });
  }
  acknowledge(worker: object, message: MountWorkerAcknowledgment): boolean {
    return this.workers.get(worker)?.get(keyFor(message))?.acknowledge() ?? false;
  }
  rejected(worker: object, message: MountWorkerRejection): boolean {
    return this.workers.get(worker)?.get(keyFor(message))?.rejected(message.outcome) ?? false;
  }
  close(worker: object, reason: unknown): void {
    const pending = this.workers.get(worker);
    this.workers.delete(worker);
    for (const delivery of pending?.values() ?? []) delivery.reject(reason);
  }
}
