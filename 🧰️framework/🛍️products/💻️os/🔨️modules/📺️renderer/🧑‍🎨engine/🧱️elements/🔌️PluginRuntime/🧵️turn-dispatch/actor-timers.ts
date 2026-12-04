/** ⏱️ Routes timer effects to the exact activation owner before host-effect projection. */
import { createActorTimers, createOpeningTimerQueue } from "../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/⏱️timers/🟦️.ts";
import type { WireTurnResult } from "../🪝️wire-codec/🟦️.ts";
type Receiver = (value: { id: bigint; afterMs: number; repeat: boolean }) => void;
const receivers = new Map<string, Receiver>();
export function registerActorTimerReceiver(actorId: string, receiver: Receiver): () => void {
  if (receivers.has(actorId)) throw new Error("actor-timer.owner-exists");
  receivers.set(actorId, receiver);
  return () => { if (receivers.get(actorId) === receiver) receivers.delete(actorId); };
}
export function deliverActorTimerTurn(actorId: string, turn: WireTurnResult): WireTurnResult {
  const receiver = receivers.get(actorId);
  if (!receiver || !turn.effects.some(effect => effect.tag === "set-timer")) return turn;
  const effects = turn.effects.filter(effect => {
    if (effect.tag !== "set-timer") return true;
    receiver(effect.val as { id: bigint; afterMs: number; repeat: boolean });
    return false;
  });
  return { ...turn, effects };
}

/** 🪢️ Holds timer deliveries through opening, then hands them to the live actor in FIFO order. */
export function createMountedActorTimerOwner(actorId: string, scheduler: { schedule(run: () => void, delay: number): () => void }, live: () => boolean, deliver: (id: bigint) => Promise<void>, onError: (error: unknown) => void) {
  const queue = createOpeningTimerQueue();
  let mounted = false;
  const timers = createActorTimers(scheduler, live, id => mounted ? deliver(id) : queue.deliver(id), onError);
  const unregister = registerActorTimerReceiver(actorId, timers.arm);
  const mount = async (): Promise<void> => {
    for (let entry = queue.take(); entry; entry = queue.take()) {
      try { await deliver(entry.id); entry.complete(); } catch (error) { entry.fail(error); throw error; }
    }
    mounted = true;
  };
  const dispose = (): void => { unregister(); timers.dispose(); queue.close(new Error("actor-timer.retired")); };
  return { queue, pending: timers.pending, mount, dispose };
}
