/** 🔀️ Where the prepared creations of a job go in the current drawing; twin of the Rust module for one sibling list. */
export type Mutation = { delete: string } | { create: string; index: number };

/** ⚖️ The sibling order after settling `mutations`, prepared against `base`, on `current`. */
export function settledOrder(base: readonly string[], current: readonly string[], mutations: readonly Mutation[]): string[] {
  let old = [...base], next = [...current];
  for (const mutation of mutations) {
    if ("delete" in mutation) {
      old = old.filter(id => id !== mutation.delete);
      next = next.filter(id => id !== mutation.delete);
      continue;
    }
    const index = Math.min(mutation.index, old.length), previous = old[index - 1];
    old.splice(index, 0, mutation.create);
    const at = previous === undefined ? -1 : next.indexOf(previous);
    next.splice(at < 0 ? Math.min(index, next.length) : at + 1, 0, mutation.create);
  }
  return next;
}
