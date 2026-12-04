/** 🚑️ Cancels opening-only waits on shard loss without reporting a mounted session. */
export function createOpeningLossRegistry() {
  const owners = new Map<string, () => void>();
  const register = (actor: string, cancel: () => void): (() => void) => {
    if (owners.has(actor)) throw new Error("actor-opening.owner-exists");
    owners.set(actor, cancel);
    return () => { if (owners.get(actor) === cancel) owners.delete(actor); };
  };
  const lost = (actors: readonly string[]): void => {
    for (const actor of actors) { const cancel = owners.get(actor); if (cancel) { owners.delete(actor); try { cancel(); } catch (error) { console.error("actor-opening.cancel-failed", error); } } }
  };
  return { register, lost };
}
