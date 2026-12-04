/** ⏱️ Keeps request-actor timers under the actor ingress owner. */
import { createActorTimers, createOpeningTimerQueue } from "../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/⏱️timers/🟦️.ts";
import { createRetiredRequests, retiredResponsesOnly } from "../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📥️inbound-request/retired.ts";
import { wireTurnStatusTag, type WireVariant } from "../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import { registerActorTimerReceiver } from "./actor-timers.ts";

export function createRequestActorTimerOwner(actorId: string, live: () => boolean, serialize: <T>(run: () => Promise<T>) => Promise<T>, submit: (id: bigint) => Promise<{ readonly effects: readonly WireVariant[]; readonly uiPatches?: readonly unknown[]; readonly status?: unknown }>) {
  const queue = createOpeningTimerQueue();
  const retired = createRetiredRequests();
  let fault: unknown;
  let active = false;
  let draining = false;
  let disposed = false;
  const stop = (error: unknown) => { if (disposed) return; disposed = true; fault = error; unregister(); timers.dispose(); queue.close(error); };
  const kick = () => {
    if (disposed || active || draining) return;
    draining = true;
    void serialize(async () => {
      if (disposed || active) return;
      for (let entry = queue.take(); entry; entry = queue.take()) {
        try {
          if (!live()) throw new Error("actor-timer.retired");
          const turn = await submit(entry.id);
          if (!retiredResponsesOnly(turn.effects, retired) || turn.uiPatches?.length || wireTurnStatusTag(turn.status) === "more-work") throw new Error("actor-timer.unowned-effects");
          entry.complete();
        } catch (error) { entry.fail(error); throw error; }
      }
    }).catch(stop).finally(() => { draining = false; if (!disposed && !active) { const entry = queue.take(); if (entry) { entry.release(); kick(); } } });
  };
  const timers = createActorTimers({ schedule: (run, delay) => { const timer = setTimeout(run, delay); return () => clearTimeout(timer); } }, live, id => { const delivery = queue.deliver(id); kick(); return delivery; }, stop);
  const unregister = registerActorTimerReceiver(actorId, timers.arm);
  return {
    pending: timers.pending,
    retire: retired.retire,
    next: queue.next,
    enter: () => { if (disposed) throw fault; active = true; },
    leave: () => { active = false; kick(); },
    dispose: () => stop(new Error("actor-timer.retired")),
  };
}
