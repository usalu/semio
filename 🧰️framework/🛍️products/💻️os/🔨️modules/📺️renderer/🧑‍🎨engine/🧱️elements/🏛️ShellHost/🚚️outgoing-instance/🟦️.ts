/** 🚚️ What happens to a program instance the shell has switched away from, until it is closed; twin of `🦀️.rs`. */

export const CANCEL_BOUND_MS = 270_000;
export const COMMIT_BOUND_MS = 30_000;
export const DRAIN_BOUND_MS = 30_000;
export const WAIT_BOUND_MS = 600_000;

export type Phase = "cancelling" | "committing" | "waiting" | "draining" | "failed" | "closing";
export type Outgoing = { readonly key: string; readonly phase: Phase; readonly since: number; readonly queued?: number };
export type Event =
  | { readonly kind: "switchAway" | "idle" | "persisted" | "persistFailed" | "switchBack" | "retry" | "discard"; readonly key: string; readonly at: number }
  | { readonly kind: "answered"; readonly key: string; readonly at: number; readonly committing: number }
  | { readonly kind: "destroyed"; readonly key: string }
  | { readonly kind: "tick"; readonly at: number }
  | { readonly kind: "lockFree"; readonly at: number };
export type Effect = { readonly kind: "retireOperations" | "persist" | "destroy" | "reuse" | "reopenAfterClose" | "tellFailure" | "tellStillWaiting" | "tellStillRunning"; readonly key: string };
export type Step = { readonly state: readonly Outgoing[]; readonly effects: readonly Effect[] };

const BOUNDS: Partial<Record<Phase, number>> = { cancelling: CANCEL_BOUND_MS, committing: COMMIT_BOUND_MS, draining: DRAIN_BOUND_MS };

/** ⚙️ One event; instances that are not named stay as they are. */
export function step(state: readonly Outgoing[], event: Event): Step {
  if (event.kind === "tick") {
    const late = state.filter((entry) => BOUNDS[entry.phase] !== undefined && event.at - entry.since >= BOUNDS[entry.phase]!);
    const stuck = state.filter((entry) => entry.phase === "waiting" && event.at - entry.queued! >= WAIT_BOUND_MS);
    if (!late.length && !stuck.length) return { state, effects: [] };
    return {
      state: state.map((entry) => (late.includes(entry) || stuck.includes(entry) ? { ...entry, phase: "failed", since: event.at } : entry)),
      effects: [...late.map((entry): Effect => ({ kind: entry.phase === "draining" ? "tellFailure" : "tellStillRunning", key: entry.key })), ...stuck.map((entry): Effect => ({ kind: "tellStillWaiting", key: entry.key }))],
    };
  }
  if (event.kind === "lockFree") {
    const next = state.some((entry) => entry.phase === "draining") ? undefined : state.find((entry) => entry.phase === "waiting");
    if (!next) return { state, effects: [] };
    return { state: state.map((entry) => (entry === next ? { ...entry, phase: "draining", since: event.at } : entry)), effects: [{ kind: "persist", key: next.key }] };
  }
  const entry = state.find((each) => each.key === event.key);
  if (event.kind === "switchAway") {
    if (entry) return { state, effects: [] };
    return { state: [...state, { key: event.key, phase: "cancelling", since: event.at }], effects: [{ kind: "retireOperations", key: event.key }] };
  }
  if (!entry) return { state, effects: [] };
  const to = (phase: Phase, at: number, ...effects: Effect["kind"][]): Step => ({ state: state.map((each) => (each === entry ? { ...each, phase, since: at, ...(phase === "waiting" ? { queued: at } : {}) } : each)), effects: effects.map((kind) => ({ kind, key: entry.key })) });
  const drop = (...effects: Effect["kind"][]): Step => ({ state: state.filter((each) => each !== entry), effects: effects.map((kind) => ({ kind, key: entry.key })) });
  const same: Step = { state, effects: [] };
  switch (event.kind) {
    case "answered": return entry.phase === "cancelling" && event.committing > 0 ? to("committing", event.at) : same;
    case "idle": return entry.phase === "cancelling" || entry.phase === "committing" ? to("waiting", event.at) : same;
    case "persisted": return entry.phase === "draining" ? to("closing", event.at, "destroy") : same;
    case "persistFailed": return entry.phase === "draining" ? to("failed", event.at, "tellFailure") : same;
    case "retry": return entry.phase === "failed" ? to("cancelling", event.at) : same;
    case "discard": return entry.phase === "failed" ? to("closing", event.at, "destroy") : same;
    case "switchBack": return entry.phase === "closing" ? { state, effects: [{ kind: "reopenAfterClose", key: entry.key }] } : drop("reuse");
    case "destroyed": return entry.phase === "closing" ? drop() : same;
  }
}

/** 🔒️ Whether leaving the page would lose something. */
export const unsaved = (state: readonly Outgoing[]): boolean => state.some((entry) => entry.phase !== "closing");

export type FirstSaveStep = "wait" | "run" | "stay";

/** 💾️ The save before the switch: it waits for the person's running transfer and never fails because of it; Cancel stays in the old document. */
export const firstSaveStep = (busy: boolean, cancelled: boolean): FirstSaveStep => (cancelled ? "stay" : busy ? "wait" : "run");

/** ✂️ Whether leaving cancels an operation: only a long job the app declares abandonable, never while a command is being repeated; in doubt it counts as finished by the person. */
export const cancelledOnLeaving = (abandonable: boolean, repeating: boolean): boolean => abandonable && !repeating;
