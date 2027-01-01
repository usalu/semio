import type { NaturalSourceLaneV1 } from "../../../../🧱️elements/🔌️PluginRuntime/📚️natural-source/🚪️runtime/🟦️.ts";

/** 🪪️ A captured actor lifetime. Retirement keeps it valid until its held lane settles. */
export type WgpuNaturalLaneScopeV1 = Readonly<{ actorId: string; assertCurrent: () => void }>;

/** 🔌️ WGPU-owned primitives used by the held natural-source lane. */
export type WgpuNaturalLanePortsV1<S extends WgpuNaturalLaneScopeV1> = Readonly<{
  capture: (instance: number) => S;
  serialize: <T>(actor: string, work: () => Promise<T>) => Promise<T>;
  lane: (scope: S) => NaturalSourceLaneV1;
}>;

type Owner = { closing: boolean; uncertain: boolean; active: number; controllers: Set<AbortController>; pending: Set<Promise<unknown>>; retirement?: Promise<void> };

/** 🚦️ Holds the actor lane until a transfer and its own terminal settlement return. */
export function createWgpuNaturalLaneOwnerV1<S extends WgpuNaturalLaneScopeV1>(ports: WgpuNaturalLanePortsV1<S>) {
  const owners = new Map<number, Owner>();
  const ownerFor = (instance: number): Owner => {
    let owner = owners.get(instance);
    if (!owner) { owner = { closing: false, uncertain: false, active: 0, controllers: new Set(), pending: new Set() }; owners.set(instance, owner); }
    return owner;
  };
  return {
    hold<T>(instance: number, run: (lane: NaturalSourceLaneV1, signal: AbortSignal, confirmedFailure: () => void) => Promise<T>): Promise<T> {
      const owner = ownerFor(instance);
      if (owner.closing || owner.uncertain) return Promise.reject(new Error("natural-source.owner-unavailable"));
      const scope = ports.capture(instance);
      scope.assertCurrent();
      const controller = new AbortController();
      owner.controllers.add(controller);
      let started = false, confirmed = false;
      const task = Promise.resolve().then(() => ports.serialize(scope.actorId, async () => {
        if (owner.closing || owner.uncertain || controller.signal.aborted) throw new Error("natural-source.owner-retired");
        scope.assertCurrent();
        started = true;
        owner.active++;
        try {
          const inner = ports.lane(scope);
          const lane: NaturalSourceLaneV1 = {
            seq: inner.seq,
            watch: inner.watch,
            turn: (events, page) => { scope.assertCurrent(); return inner.turn(events, page); },
            settle: (turns, acknowledgements) => { scope.assertCurrent(); return inner.settle(turns, acknowledgements); },
          };
          return await run(lane, controller.signal, () => { confirmed = true; });
        } catch (error) {
          if (!confirmed) owner.uncertain = true;
          throw error;
        } finally { owner.active--; }
      }));
      owner.pending.add(task);
      void task.then(() => { owner.pending.delete(task); owner.controllers.delete(controller); }, () => { if (started && !confirmed) owner.uncertain = true; owner.pending.delete(task); owner.controllers.delete(controller); });
      return task;
    },
    retiring(instance: number): boolean {
      const owner = owners.get(instance);
      return !!owner && owner.closing && !owner.uncertain && owner.active > 0;
    },
    retire(instance: number): Promise<void> {
      const owner = ownerFor(instance);
      if (owner.retirement) return owner.retirement;
      owner.closing = true;
      for (const controller of owner.controllers) controller.abort();
      owner.retirement = Promise.allSettled([...owner.pending]).then(() => {
        if (owner.uncertain) throw new Error("natural-source.retirement-unconfirmed");
        if (owners.get(instance) === owner) owners.delete(instance);
      });
      return owner.retirement;
    },
  };
}

/** 🪪️ Allows only the exact retained natural-source owner to finish background retirement work. */
export function wgpuNaturalBackgroundLiveV1(sameOwner: boolean, disposing: boolean, closing: boolean, retiring: boolean): boolean {
  return sameOwner && (retiring || (!disposing && !closing));
}
