const actors = new WeakMap<object, Map<number, string>>();

/** 🪪️ Returns the actor attributed at an instance's creation. */
export function instanceActorV1(handle: object, instanceId: number): string | undefined {
  return actors.get(handle)?.get(instanceId);
}

/** 🧾️ Records or clears an instance's actor attribution. */
export function recordInstanceActorV1(handle: object, instanceId: number, actor?: string): void {
  let entries = actors.get(handle);
  if (actor === undefined) { entries?.delete(instanceId); return; }
  if (entries === undefined) { entries = new Map(); actors.set(handle, entries); }
  entries.set(instanceId, actor);
}

/** 🧹️ Retires all attributions owned by a disposed handle. */
export function clearInstanceActorsV1(handle: object): void {
  actors.delete(handle);
}
