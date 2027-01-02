import type { MountTransition } from "./bim-mount-ingress";

type BoundMount = Readonly<{
  scope: Readonly<{ spaceId: string; documentId: string }>;
  clientInstanceId: string;
  activationGeneration: string;
  transition: MountTransition;
}>;
export type MountWorkerRequest = BoundMount & Readonly<{ kind: "browser-actor-mount-transition" }>;
export type MountWorkerAcknowledgment = BoundMount & Readonly<{ kind: "browser-actor-mount-transition-ack" }>;

type Pending = Readonly<{ acknowledge(): boolean; reject(reason: unknown): void }>;

/** 🧷️ Identifies a complete mount transition within a Worker activation. */
function keyFor({ scope, clientInstanceId, activationGeneration, transition }: BoundMount): string {
  const { session, sequence, type, windowId, kind, incarnation } = transition;
  return JSON.stringify([scope.spaceId, scope.documentId, clientInstanceId, activationGeneration, session, sequence, type, windowId, kind, incarnation]);
}

/** 📮️ Reconciles mount acknowledgments from their exact sending Worker. */
export class MountWorkerMailbox {
  private readonly workers = new WeakMap<object, Map<string, Pending>>();

  async send(
    worker: object,
    request: MountWorkerRequest,
    post: (request: MountWorkerRequest) => void,
    isCurrent: () => boolean,
    signal: AbortSignal,
  ): Promise<MountTransition> {
    signal.throwIfAborted();
    const retired = () => Error("Worker activation no longer owns this mount");
    if (!isCurrent()) throw retired();
    let deliveries = this.workers.get(worker);
    if (!deliveries) {
      deliveries = new Map();
      this.workers.set(worker, deliveries);
    }
    const key = keyFor(request);
    if (deliveries.has(key)) throw Error("Mount delivery already pending");
    const pending = deliveries;
    return new Promise((resolve, reject) => {
      const finish = () => {
        signal.removeEventListener("abort", abort);
        pending.delete(key);
      };
      const fail = (reason: unknown) => { finish(); reject(reason); };
      const abort = () => fail(signal.reason);
      pending.set(key, {
        acknowledge() {
          if (!isCurrent()) { fail(retired()); return false; }
          finish();
          resolve(request.transition);
          return true;
        },
        reject: fail,
      });
      signal.addEventListener("abort", abort, { once: true });
      try { post(request); } catch (error) { fail(error); }
    });
  }

  acknowledge(worker: object, message: MountWorkerAcknowledgment): boolean {
    return this.workers.get(worker)?.get(keyFor(message))?.acknowledge() ?? false;
  }

  close(worker: object, reason: unknown): void {
    const pending = this.workers.get(worker);
    this.workers.delete(worker);
    for (const delivery of pending?.values() ?? []) delivery.reject(reason);
  }
}
