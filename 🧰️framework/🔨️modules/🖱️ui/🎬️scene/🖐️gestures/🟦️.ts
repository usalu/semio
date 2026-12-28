//#region 🎚️ContinuousGestureLane
/** 🎚️ What a continuous gesture (a dragged slider, a held spinner) needs from its host: ONE way to
 * send a value, whose promise settles when the receiver has finished with it, and one way to cancel
 * the press (`abort`, the scrub protocol's host cancel — the receiver drops the press with zero
 * trace). A sink that answers `void` makes the lane degenerate into "send everything", which is the
 * shape this type exists to forbid. */
export type ContinuousGestureLanePorts<Value> = Readonly<{
  readonly send: (value: Value, phase: ContinuousGesturePhase) => void | Promise<void>;
  readonly abort?: (reason: ContinuousGestureAbortReason) => void | Promise<void>;
  readonly onFault?: (error: unknown) => void;
}>;

/** 🏁️ `live` is a value the user is still moving through; `commit` is the value they released on.
 * The distinction is the receiver's, not the lane's: the lane guarantees only that the LAST value of
 * a gesture is always sent as `commit`, whatever the traffic before it. */
export type ContinuousGesturePhase = "live" | "commit";

/** 🧯️ Why a host cancels an open press (`🛠️tool-machine` `ToolAbortReason` minus the tool's own abort). */
export type ContinuousGestureAbortReason = "blur" | "captureLost" | "frozen" | "baseMoved" | "retired";

export type ContinuousGestureLane<Value> = {
  readonly offer: (value: Value) => void;
  readonly commit: (value?: Value) => void;
  readonly commitExact: (value: Value) => void;
  readonly abort: (reason: ContinuousGestureAbortReason) => void;
  readonly open: () => boolean;
  readonly inFlight: () => boolean;
  readonly owed: () => Value | null;
  readonly sent: () => number;
};

/** 🔢️ Page-wide press serial behind {@link continuousPressIdentity}. */
let continuousPressSerial = 0;

/** 🪪️ A fresh press identity for the control `key`: `<key>:<ms>:<serial>` with a page-wide serial, so two presses of one
 * control in the same millisecond still carry distinct identities and the guest never takes the second for a late tick of
 * the first it already closed (scrub protocol, `📓️api-scrub-machine.md` of ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING). */
export function continuousPressIdentity(key: string): string {
  continuousPressSerial += 1;
  return `${key}:${Date.now()}:${continuousPressSerial}`;
}

/** 🤝️ Whether a port's answer is a promise to wait for; any other answer settles its round trip at once. */
function isPromiseLike(value: unknown): value is PromiseLike<void> {
  return typeof (value as { readonly then?: unknown } | null | undefined)?.then === "function";
}

/** 🛣️ One round trip runs at a time. Only the unfinished gesture can replace its latest preview.
 * Each release stays in issue order, including exact entries that arrive before earlier replies.
 * A cancellation reaches the host only if it saw a preview for that press.
 */
export function createContinuousGestureLane<Value>(ports: ContinuousGestureLanePorts<Value>): ContinuousGestureLane<Value> {
  type Delivery = { phase: ContinuousGesturePhase; value: Value } | { phase: "abort"; reason: ContinuousGestureAbortReason };
  const pending: Delivery[] = [];
  let inFlight = false;
  let previewSent = false;
  let current: { value: Value } | null = null;
  let cancelled = false;
  let sent = 0;
  const pump = (): void => {
    if (inFlight) return;
    while (pending.length) {
      const next = pending.shift()!;
      inFlight = true;
      try {
        let settled: unknown;
        if (next.phase === "abort") settled = ports.abort?.(next.reason);
        else {
          if (next.phase === "live") previewSent = true;
          sent++;
          settled = ports.send(next.value, next.phase);
        }
        if (isPromiseLike(settled)) {
          void Promise.resolve(settled)
            .catch((error: unknown) => ports.onFault?.(error))
            .finally(() => {
              inFlight = false;
              pump();
            });
          return;
        }
      } catch (error) {
        ports.onFault?.(error);
      }
      inFlight = false;
    }
  };
  const enqueue = (delivery: Delivery): void => {
    if (pending.at(-1)?.phase === "live") pending.pop();
    pending.push(delivery);
    pump();
  };
  const publishCommit = (value: Value): void => {
    current = null;
    previewSent = false;
    cancelled = false;
    enqueue({ phase: "commit", value });
  };
  return {
    offer(value) {
      current = { value };
      cancelled = false;
      enqueue({ phase: "live", value });
    },
    commit(value) {
      if (cancelled) {
        cancelled = false;
        return;
      }
      if (value !== undefined) publishCommit(value);
      else if (current) publishCommit(current.value);
    },
    commitExact: publishCommit,
    abort(reason) {
      if (!current) return;
      current = null;
      cancelled = true;
      if (pending.at(-1)?.phase === "live") pending.pop();
      if (!previewSent) return;
      previewSent = false;
      enqueue({ phase: "abort", reason });
    },
    open: () => current !== null,
    inFlight: () => inFlight,
    owed: () => {
      const tail = pending.at(-1);
      return tail && tail.phase !== "abort" ? tail.value : null;
    },
    sent: () => sent,
  };
}
//#endregion 🎚️ContinuousGestureLane

export const textEditorActions = {
  edit: "textEdit",
  splice: "textSplice",
  select: "textSelect",
  hover: "textHover",
  requestCompletions: "requestCompletions",
  commitRename: "commitRename",
  formatDocument: "formatDocument",
} as const;
