import { shardTurnCarriesNothingV1 } from "@semio-tech/framework-actor/wire-turn/more-work-drive";
import { hostContinuations } from "@semio-tech/framework/async/continuation";
import { continueOpeningWithTimers, createActorTimers, createOpeningTimerQueue } from "../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/⏱️timers/🟦️.ts";

/** ⏱️ Routes an activation's timer effects through its opening owner or live serialized driver. */
export function createWgpuActorTimers(live: () => boolean, deliver: (id: bigint) => Promise<void>, onError: (error: unknown) => void, scheduler: { schedule(run: () => void, delay: number): () => void } = hostContinuations) {
  const opening = createOpeningTimerQueue();
  let isOpening = true;
  const timers = createActorTimers(scheduler, live, id => isOpening ? opening.deliver(id) : deliver(id), onError);
  const observed = new WeakSet<object>();
  const observe = (raw: unknown): void => {
    if (!raw || typeof raw !== "object" || observed.has(raw)) return;
    observed.add(raw);
    const result = raw as { effects?: unknown; receipts?: unknown; results?: unknown };
    if (Array.isArray(result.receipts) && Array.isArray(result.results)) for (const turn of result.results) observe(turn);
    const effects = result.effects;
    if (!Array.isArray(effects)) return;
    for (const effect of effects) {
      if (!effect || typeof effect !== "object" || effect.tag !== "set-timer") continue;
      const value = effect.val;
      if (!value || typeof value !== "object") throw new Error("wgpu-timer.invalid-effect");
      const id = typeof value.id === "bigint" ? value.id : typeof value.id === "number" && Number.isSafeInteger(value.id) ? BigInt(value.id) : typeof value.id === "string" && /^(0|[1-9][0-9]*)$/.test(value.id) ? BigInt(value.id) : -1n;
      timers.arm({ id, afterMs: value.afterMs, repeat: value.repeat });
    }
  };
  const opened = (): void => {
    isOpening = false;
    let entry;
    while ((entry = opening.take())) {
      const due = entry;
      void deliver(due.id).then(due.complete, due.fail);
    }
  };
  const dispose = (): void => { timers.dispose(); opening.close(new Error("wgpu-timer.retired")); };
  return { observe, opening, opened, dispose, pending: timers.pending };
}

/** 🤫️ Treats only already-owned timer effects and their wake as quiet during opening. */
export function wgpuOpeningTimerQuiet(turn: { original?: object; effects: readonly { tag?: string }[] }, timerPending: boolean): boolean {
  return shardTurnCarriesNothingV1({ ...turn.original, effects: turn.effects.filter(effect => effect.tag !== "set-timer"), ...(timerPending ? { nextWake: null } : {}) });
}

/** 🚪️ Preserves every original opening turn while admitted timers advance the same lifecycle. */
export async function collectWgpuOpeningTurns<T>(first: T, timers: ReturnType<typeof createWgpuActorTimers>, port: { check(): void; captured(): boolean; more(turn: T): boolean; quiet(turn: T): boolean; poll(): Promise<T>; pollTimer(id: bigint): Promise<T> }): Promise<T[]> {
  const turns = [first];
  const record = async (result: Promise<T>) => { const turn = await result; turns.push(turn); return turn; };
  await continueOpeningWithTimers(first, {
    opening: () => { port.check(); return !port.captured(); },
    moreWork: port.more,
    quiet: port.quiet,
    poll: () => record(port.poll()),
    pollTimer: id => record(port.pollTimer(id)),
    timersPending: () => timers.pending() > 0,
    take: timers.opening.take,
    next: timers.opening.next,
  });
  return turns;
}

/** 📮️ Keeps request-actor timers on the same actor mailbox as complete inbound exchanges. */
export function createWgpuRequestTimers(live: () => boolean, serialize: <T>(work: () => Promise<T>) => Promise<T>, idleTurn: (id: bigint) => Promise<void>, onError: (error: unknown) => void, scheduler: { schedule(run: () => void, delay: number): () => void } = hostContinuations) {
  const due = createOpeningTimerQueue();
  let busy = false, draining = false, requested = false, closed = false;
  const kick = () => {
    requested = true;
    if (busy || draining || closed || !live()) return;
    draining = true; requested = false;
    void serialize(async () => {
      if (closed || !live()) return;
      let entry;
      while ((entry = due.take())) {
        try { await idleTurn(entry.id); entry.complete(); }
        catch (error) { entry.fail(error); throw error; }
      }
    }).catch(error => { if (!closed) { due.close(error); onError(error); } }).finally(() => { draining = false; if (requested && !busy) kick(); });
  };
  const actor = createWgpuActorTimers(live, id => { const result = due.deliver(id); kick(); return result; }, onError, scheduler);
  actor.opened();
  const dispose = () => { if (closed) return; closed = true; actor.dispose(); due.close(new Error("wgpu-timer.retired")); };
  const owner = { ...actor, dispose };
  const run = <T>(work: (ports: { timersPending(): boolean; nextTimer: typeof due.next }) => Promise<T>): Promise<T> => serialize(async () => {
    if (closed || !live()) throw new Error("wgpu-timer.retired");
    busy = true;
    try { return await work({ timersPending: () => actor.pending() > 0, nextTimer: due.next }); }
    finally { busy = false; kick(); }
  });
  return { owner, run, dispose };
}

const actors = new Map<string, ReturnType<typeof createWgpuActorTimers>>();
/** 📥️ Observes exactly the original result of an actor turn. */
export function observeWgpuActorTimers(actor: string, result: unknown): void { actors.get(actor)?.observe(result); }
/** 🪪️ Registers the exact lifecycle owner and returns its identity-safe retirement. */
export function registerWgpuActorTimers(actor: string, owner: ReturnType<typeof createWgpuActorTimers>): () => void {
  if (actors.has(actor)) throw new Error("wgpu-timer.owner-exists");
  actors.set(actor, owner);
  return () => { if (actors.get(actor) === owner) actors.delete(actor); owner.dispose(); };
}

/** 🛑️ Cancels only the timer owner of the exact lost actor. */
export function retireWgpuActorTimers(actor: string): void {
  const owner = actors.get(actor);
  if (!owner) return;
  actors.delete(actor);
  owner.dispose();
}
