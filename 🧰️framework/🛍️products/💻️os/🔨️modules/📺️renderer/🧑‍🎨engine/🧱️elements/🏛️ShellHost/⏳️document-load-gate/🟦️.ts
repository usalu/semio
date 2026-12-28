/** ⏳️ Holds the inputs a loading document cannot take, so the guest never has to refuse them.
 *
 * 🧭️ The guest answers `document.loading` to every verb that would read or edit the document being replaced
 * (`🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🧷️command-routes/🦀️.rs`); that refusal fails the whole actor turn and its held
 * refusal then fails the load itself. The host therefore decides first, per input: `drop` an ephemeral note or hover,
 * `pass` the load's own cancel, or `defer` everything else until the load has settled, in arrival order. */
import { sessionInstanceKeyV1 } from "../🔀️surface-switch/🟦️.ts";

export const DOCUMENT_LOADING_CODE_V1 = "document.loading";
export const DOCUMENT_LOAD_DEFER_CAPACITY_V1 = 64;

export type DocumentLoadWaitPolicyV1 = "pass" | "drop" | "defer";

/** 🚦️ What a load does to one input of the loading document: nothing at all is admitted for it. The ephemeral shell-chrome
 * journal note, a hover and a tick other than a camera report are dropped (the replaced document owns no row for them), the cancel of the load itself passes,
 * and everything else, an automatic checkpoint included, waits until the load has ended: a command the guest admits during a
 * load holds its lane and the load never advances. */
export function documentLoadWaitPolicyV1(actionId: string, kind: string | undefined, ephemeralNoteActionId: string, origin?: string): DocumentLoadWaitPolicyV1 {
  if (actionId === ephemeralNoteActionId || kind === "interaction" || (origin === "tick" && actionId !== "setCamera")) return "drop";
  return actionId === "historyEditCancelReplay" ? "pass" : "defer";
}

export type DocumentLoadGateV1 = {
  readonly begin: (pluginId: string, instanceId: number) => () => void;
  readonly loading: (pluginId: string, instanceId: number) => boolean;
  /** 🪦️ Forgets the loads of an instance that is gone and lets the inputs parked behind them go. */
  readonly retire: (pluginId: string, instanceId: number) => void;
  readonly captureActive: (pluginId: string, instanceId: number) => (() => boolean) | null;
  readonly deferred: (pluginId: string, instanceId: number) => number;
  /** 🛑️ Whether the person asked to cancel the load now running: it stops showing as loading at once, while the program still retires what it held. */
  readonly cancelling: (pluginId: string, instanceId: number) => boolean;
  readonly markCancelling: (pluginId: string, instanceId: number) => void;
  readonly settled: (pluginId: string, instanceId: number, signal?: AbortSignal) => Promise<"settled" | "queue-full">;
};

type Waiter = { readonly resolve: () => void; readonly reject: (reason: unknown) => void };
type Slot = { loads: number; revision: number; readonly waiters: Waiter[] };

/** 🚪️ Counts the loads running per `(pluginId, instanceId)` and parks the deferred inputs behind them. `begin` answers an
 * idempotent release; the last release wakes every parked input in the order it arrived, a cancelled one leaves the queue. */
export function createDocumentLoadGateV1(capacity: number = DOCUMENT_LOAD_DEFER_CAPACITY_V1): DocumentLoadGateV1 {
  const slots = new Map<string, Slot>();
  const stopping = new Set<string>();
  const key = sessionInstanceKeyV1;
  return {
    begin: (pluginId, instanceId) => {
      const id = key(pluginId, instanceId);
      const slot = slots.get(id) ?? { loads: 0, revision: 0, waiters: [] };
      slots.set(id, slot);
      slot.loads += 1;
      slot.revision += 1;
      let released = false;
      return () => {
        if (released) return;
        released = true;
        slot.loads -= 1;
        slot.revision += 1;
        if (slot.loads > 0) return;
        slots.delete(id);
        stopping.delete(id);
        for (const waiter of slot.waiters.splice(0)) waiter.resolve();
      };
    },
    loading: (pluginId, instanceId) => (slots.get(key(pluginId, instanceId))?.loads ?? 0) > 0,
    retire: (pluginId, instanceId) => {
      const id = key(pluginId, instanceId), slot = slots.get(id);
      slots.delete(id);
      stopping.delete(id);
      for (const waiter of slot?.waiters.splice(0) ?? []) waiter.resolve();
    },
    captureActive: (pluginId, instanceId) => {
      const id = key(pluginId, instanceId), slot = slots.get(id);
      if (!slot || slot.loads !== 1 || stopping.has(id)) return null;
      const revision = slot.revision;
      return () => slots.get(id) === slot && slot.loads === 1 && slot.revision === revision && !stopping.has(id);
    },
    deferred: (pluginId, instanceId) => slots.get(key(pluginId, instanceId))?.waiters.length ?? 0,
    cancelling: (pluginId, instanceId) => stopping.has(key(pluginId, instanceId)),
    markCancelling: (pluginId, instanceId) => {
      const id = key(pluginId, instanceId);
      if (slots.has(id)) stopping.add(id);
    },
    settled: (pluginId, instanceId, signal) => {
      const slot = slots.get(key(pluginId, instanceId));
      if (slot === undefined) return Promise.resolve("settled");
      if (slot.waiters.length >= capacity) return Promise.resolve("queue-full");
      if (signal?.aborted) return Promise.reject(signal.reason);
      return new Promise<"settled" | "queue-full">((resolve, reject) => {
        const waiter: Waiter = { resolve: () => { signal?.removeEventListener("abort", abort); resolve("settled"); }, reject };
        const abort = () => {
          const at = slot.waiters.indexOf(waiter);
          if (at >= 0) slot.waiters.splice(at, 1);
          reject(signal!.reason);
        };
        signal?.addEventListener("abort", abort, { once: true });
        slot.waiters.push(waiter);
      });
    },
  };
}

/** 📷️ Correlates a passive camera cancellation with the one unchanged live load that admitted it. */
export function passiveCameraLoadCancellationV1(origin: string, verb: string, kind: string | undefined, fault: string, currentLoad: (() => boolean) | null): boolean {
  return origin === "tick" && verb === "setCamera" && kind === "view" && fault === "interactive-job.cancelled" && currentLoad?.() === true;
}

/** 🏁️ How a whole-document load ended without a document. */
export type DocumentLoadEndV1 = "cancelled" | "failed";

/** 🧾️ Records on the effect owner that its load ended without a document, so the action that carried it reads as not applied. */
export function noteDocumentLoadEndV1(owner: { documentLoad?: DocumentLoadEndV1 }, cancelled: boolean): void {
  owner.documentLoad = cancelled ? "cancelled" : "failed";
}

/** 🧾️ The refusal detail of an action whose document load ended without a document, `undefined` when it loaded or carried none. */
export function documentLoadRefusalDetailV1(owner: { readonly documentLoad?: DocumentLoadEndV1 }): string | undefined {
  return owner.documentLoad === undefined ? undefined : `document-load.${owner.documentLoad}`;
}

/** 🏃️ Whether a load status is still moving the document in: only then does the loading band show, and a cancelled load stops showing it at once while the program retires what it held. */
export function documentLoadRunningV1(state: string): boolean {
  return state === "pending" || state === "running";
}

/** ⏯️ Delivers an owned continuation after its target document settles, including a load that raced the first dispatch. */
export async function dispatchAfterDocumentLoadV1(gate: DocumentLoadGateV1, pluginId: string, instanceId: number, current: () => boolean, dispatch: () => Promise<void>, loadingRefusal: (error: unknown) => boolean): Promise<void> {
  let retried = false;
  while (current()) {
    while (gate.loading(pluginId, instanceId)) {
      if (await gate.settled(pluginId, instanceId) === "queue-full") throw new Error(DOCUMENT_LOADING_CODE_V1 + ": queue-full");
      if (!current()) return;
    }
    try { await dispatch(); return; }
    catch (error) {
      if (retried || !loadingRefusal(error)) throw error;
      retried = true;
    }
  }
}
