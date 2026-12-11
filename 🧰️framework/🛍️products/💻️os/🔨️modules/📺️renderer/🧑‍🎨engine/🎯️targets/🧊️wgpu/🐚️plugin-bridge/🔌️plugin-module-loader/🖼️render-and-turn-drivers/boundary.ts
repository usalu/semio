/** 🚦️ Holds cancellation work beside one exact actor ingress until its owner reaches a safe boundary. */
export function createWgpuIngressBoundariesV1() {
  type Entry = { readonly run: () => Promise<unknown>; readonly resolve: (value: unknown) => void; readonly reject: (error: unknown) => void };
  type Owner = { readonly activation: object; readonly pending: Entry[]; closed: boolean };
  const owners = new Map<string, Owner>();
  return {
    open(actor: string, activation: object) {
      if (owners.has(actor)) throw new Error("wgpu-ingress.owner-exists");
      const owner: Owner = { activation, pending: [], closed: false }; owners.set(actor, owner);
      return {
        drain: async () => { while (!owner.closed && owner.pending.length) { const next = owner.pending.shift()!; try { next.resolve(await next.run()); } catch (error) { next.reject(error); } } },
        close: () => { if (owner.closed) return; owner.closed = true; if (owners.get(actor) === owner) owners.delete(actor); for (const entry of owner.pending.splice(0)) entry.reject(new Error("wgpu-ingress.owner-retired")); },
      };
    },
    enqueue<T>(actor: string, activation: object, run: () => Promise<T>, wake: () => void): Promise<T> | null {
      const owner = owners.get(actor);
      if (!owner || owner.closed || owner.activation !== activation) return null;
      if (owner.pending.length >= 64) return Promise.reject(new Error("wgpu-ingress.cancel-queue-full"));
      return new Promise<T>((resolve, reject) => {
        const entry: Entry = { run, resolve: value => resolve(value as T), reject }; owner.pending.push(entry);
        try { wake(); } catch (error) { owner.pending.splice(owner.pending.indexOf(entry), 1); reject(error); }
      });
    },
  };
}
