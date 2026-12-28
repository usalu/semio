/** 🤝️ Holds replacement visuals until every member of one component gesture is ready. */
export function createComponentVisualBarrierV1<T>(originals: ReadonlyMap<string, T>) {
  const staged = new Map<string, T>();
  let closed = false;
  return {
    ids() { return originals.keys(); },
    has(id: string) { return !closed && originals.has(id); },
    original(id: string) { return originals.get(id); },
    candidate(id: string) { return staged.get(id); },
    replace(id: string, value: T): T | undefined { if (closed || !originals.has(id)) return value; const prior = staged.get(id); staged.set(id, value); return prior; },
    discard(id: string): T | undefined { const prior = staged.get(id); staged.delete(id); return prior; },
    ready() { return !closed && originals.size > 0 && staged.size === originals.size; },
    take(): Map<string, T> { if (closed) return new Map(); closed = true; const result = new Map(staged); staged.clear(); return result; },
    get closed() { return closed; },
  };
}
