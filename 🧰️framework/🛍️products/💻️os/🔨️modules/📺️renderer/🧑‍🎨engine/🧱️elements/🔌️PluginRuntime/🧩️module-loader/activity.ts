const active = new WeakMap<object, { busy(): boolean; idle: Set<() => void> }>();

/** 🪢️ Tracks overlapping requests alongside the editor instances owned by a prepared handle. */
export function createPluginActivity(handle: object, hasInstances: () => boolean) {
  let requests = 0;
  const busy = () => requests > 0 || hasInstances();
  const idle = new Set<() => void>();
  active.set(handle, { busy, idle });
  const settled = () => {
    if (!idle.size || busy()) return;
    for (const wake of [...idle]) if (idle.delete(wake)) wake();
  };
  const track = async <T>(run: () => Promise<T>): Promise<T> => {
    requests++;
    try {
      return await run();
    } finally {
      requests--;
      settled();
    }
  };
  return Object.assign(track, { settled });
}

/** 🪟️ Checks the exact handle even when a replacement has the same plugin id. */
export function pluginHandleHasActiveWorkV1(handle: object): boolean {
  return active.get(handle)?.busy() ?? false;
}

/** 💤️ Resumes queued source changes when the exact handle finishes its last request and editor. */
export function onPluginHandleWorkIdleV1(handle: object, wake: () => void): () => void {
  const owner = active.get(handle);
  if (!owner?.busy()) return () => {};
  owner.idle.add(wake);
  return () => { owner.idle.delete(wake); };
}
