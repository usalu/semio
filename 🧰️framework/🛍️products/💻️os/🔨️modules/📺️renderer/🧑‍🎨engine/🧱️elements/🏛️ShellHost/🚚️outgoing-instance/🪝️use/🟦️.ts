/** 🪝️ Runs the outgoing-instance machine against the shell's ports. */
import { useRef, useState, useEffect } from "../../../⚛️react-port/🟦️.ts";
import { step, unsaved, type Event, type Outgoing } from "../🟦️.ts";

export type OutgoingOwnerV1 = Readonly<{ session: Readonly<{ pluginId: string; instanceId: number }> }>;
/** 🔐️ The one-at-a-time lock of the person's transfers, and a save that runs without holding it. */
export type OutgoingSaveV1<S extends OutgoingOwnerV1 = OutgoingOwnerV1> = Readonly<{ busy: () => boolean; save: (owner: S, signal: AbortSignal) => Promise<void> }>;
export type OutgoingControllerV1<S extends OutgoingOwnerV1 = OutgoingOwnerV1> = Readonly<{ has: (session: S["session"]) => boolean; unsaved: () => boolean; switchAway: (owner: S) => void; switchBack: (session: S["session"]) => void }>;
export const IDLE_OUTGOING_V1: OutgoingControllerV1<never> = { has: () => false, unsaved: () => false, switchAway: () => {}, switchBack: () => {} };

export function useOutgoingInstances<S extends OutgoingOwnerV1>(ports: Readonly<{
  retireOperations: (owner: S) => Promise<void>;
  listen: (owner: S) => () => void;
  pending: (owner: S) => number;
  persist: (owner: S, signal: AbortSignal) => Promise<void>;
  busy: () => boolean;
  destroy: (owner: S) => Promise<void>;
  reuse: (owner: S) => void;
  tellFailure: (owner: S, why: "failed" | "waiting" | "running", retry: () => void, discard: () => void) => void;
}>): OutgoingControllerV1<S> {
  const state = useRef<readonly Outgoing[]>([]);
  const owned = useRef(new Map<string, { owner: S; stop: () => void }>());
  const [, show] = useState(0);
  const live = useRef(ports);
  live.current = ports;
  const keyOf = (session: S["session"]): string => `${session.pluginId}#${session.instanceId}`;
  const send = (event: Event): void => {
    const next = step(state.current, event);
    const changed = next.state !== state.current;
    state.current = next.state;
    for (const effect of next.effects) {
      const entry = owned.current.get(effect.key);
      if (!entry) continue;
      const { key } = effect, { owner } = entry, now = () => Date.now();
      if (effect.kind === "retireOperations") void live.current.retireOperations(owner).catch((error: unknown) => console.warn("outgoing instance kept its operations", error));
      else if (effect.kind === "persist") void live.current.persist(owner, new AbortController().signal).then(() => send({ kind: "persisted", key, at: now() }), () => send({ kind: "persistFailed", key, at: now() }));
      else if (effect.kind === "destroy") { entry.stop(); void live.current.destroy(owner).finally(() => { owned.current.delete(key); send({ kind: "destroyed", key }); }); }
      else if (effect.kind === "reuse") { entry.stop(); owned.current.delete(key); live.current.reuse(owner); }
      else if (effect.kind === "tellFailure" || effect.kind === "tellStillWaiting" || effect.kind === "tellStillRunning") live.current.tellFailure(owner, effect.kind === "tellFailure" ? "failed" : effect.kind === "tellStillWaiting" ? "waiting" : "running", () => send({ kind: "retry", key, at: now() }), () => send({ kind: "discard", key, at: now() }));
    }
    if (changed && next.effects.length) show((turn) => turn + 1);
  };
  useEffect(() => {
    const timer = setInterval(() => {
      for (const entry of state.current) {
        const held = owned.current.get(entry.key);
        if (held && (entry.phase === "cancelling" || entry.phase === "committing") && live.current.pending(held.owner) === 0) send({ kind: "idle", key: entry.key, at: Date.now() });
      }
      if (!state.current.length) return;
      if (!live.current.busy()) send({ kind: "lockFree", at: Date.now() });
      send({ kind: "tick", at: Date.now() });
    }, 100);
    return () => clearInterval(timer);
  }, []);
  return {
    has: (session) => owned.current.has(keyOf(session)),
    unsaved: () => unsaved(state.current),
    switchAway: (owner) => {
      const key = keyOf(owner.session);
      owned.current.set(key, { owner, stop: live.current.listen(owner) });
      send({ kind: "switchAway", key, at: Date.now() });
    },
    switchBack: (session) => send({ kind: "switchBack", key: keyOf(session), at: Date.now() }),
  };
}
