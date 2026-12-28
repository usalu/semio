import type { ClosePreparationV1, CloseReceiptV1 } from "../../../../../../🔨️modules/🛰️backbone/📨️worker-messages/🛑️close-receipt/🟦️.ts";

type CloseAddress = Omit<ClosePreparationV1, "kind">;
type CloseStatus = CloseReceiptV1["status"];
type CloseLane = {
  pending: Set<Promise<boolean>>;
  closing?: { address: CloseAddress; ready: boolean };
};

type ClosePorts<State> = Readonly<{
  lookup(documentId: string, spaceId?: string): State | undefined;
  client(state: State): string;
  settle(state: State): Promise<boolean>;
  close(state: State): void;
  post(receipt: CloseReceiptV1): void;
}>;

/** 🛑️ Retains the exact admission barrier through a successful close receipt. */
export function createTsCloseEndpointV1<State extends object>(ports: ClosePorts<State>) {
  const lanes = new WeakMap<State, CloseLane>();
  const laneFor = (state: State): CloseLane => {
    const known = lanes.get(state);
    if (known) return known;
    const lane: CloseLane = { pending: new Set() };
    lanes.set(state, lane);
    return lane;
  };

  function admit(state: State, work: () => void | Promise<void>): boolean {
    const lane = laneFor(state);
    if (lane.closing) return false;
    const task = Promise.withResolvers<boolean>();
    lane.pending.add(task.promise);
    void task.promise.then(() => lane.pending.delete(task.promise));
    try {
      void Promise.resolve(work()).then(() => task.resolve(true), () => task.resolve(false));
    } catch {
      task.resolve(false);
    }
    return true;
  }

  function prepare(address: CloseAddress): void {
    const { documentId, spaceId, clientInstanceId } = address;
    const state = ports.lookup(documentId, spaceId);
    const post = (status: CloseStatus) => ports.post({ ...address, kind: "closeReceipt", status });
    const stillOwned = (): boolean => state !== undefined && ports.lookup(documentId, spaceId) === state && ports.client(state) === clientInstanceId;
    if (state === undefined || !stillOwned()) {
      post("stale");
      return;
    }
    const lane = laneFor(state);
    if (lane.closing) {
      if (lane.closing.address.requestId !== address.requestId) post("stale");
      else if (lane.closing.ready) post("ready");
      return;
    }
    const closing = { address, ready: false };
    lane.closing = closing;
    const settle = async (): Promise<CloseStatus> => {
      const completed = await Promise.all(lane.pending);
      if (!stillOwned()) return "stale";
      if (!completed.every(result => result)) return "unsaved";
      try {
        return await ports.settle(state) ? "ready" : "unsaved";
      } catch {
        return "unsaved";
      }
    };
    void settle().then(result => {
      if (lane.closing !== closing) return;
      const status = stillOwned() ? result : "stale";
      if (status === "ready") closing.ready = true;
      else delete lane.closing;
      post(status);
    });
  }

  function invalidate(state: State): void {
    const lane = laneFor(state), closing = lane.closing;
    if (!closing) return;
    delete lane.closing;
    ports.post({ kind: "closeReceipt", ...closing.address, status: "unsaved" });
  }

  function finish(address: CloseAddress, commit: boolean): void {
    const state = ports.lookup(address.documentId, address.spaceId);
    const lane = state === undefined ? undefined : lanes.get(state), closing = lane?.closing;
    const matching = state !== undefined && ports.client(state) === address.clientInstanceId && closing?.address.requestId === address.requestId;
    let status: CloseStatus = "stale";
    if (matching && (!commit || closing.ready)) {
      delete lane!.closing;
      if (commit) {
        try { ports.close(state); status = "closed"; }
        catch { status = "unsaved"; }
      } else status = "cancelled";
    }
    ports.post({ kind: "closeReceipt", ...address, status });
  }

  return { admit, prepare, invalidate, cancel: (address: CloseAddress) => finish(address, false), commit: (address: CloseAddress) => finish(address, true) };
}
