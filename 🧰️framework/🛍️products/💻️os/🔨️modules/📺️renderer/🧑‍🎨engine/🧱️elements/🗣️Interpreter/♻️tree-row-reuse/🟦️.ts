/** ♻️ Walk-to-walk reuse of converted tree data: a row or section whose inputs are identical to the previous walk's comes back as the SAME object, so a tree whose rows did not change renders nothing.
 *
 * 🌲️ Every guest-driven change of a tree (a selection or hover mark, a revision of some other body) re-walked all rows into fresh objects, and fresh objects re-rendered every row. Retained records are immutable (a patch replaces a record), so a signature of record identities plus the few host marks a row reads decides reuse exactly.
 */

export type TreeRowReuseV1 = {
  readonly rows: Map<string, { readonly signature: readonly unknown[]; readonly data: unknown }>;
  readonly keysByDomId: Map<string, string>;
  readonly pickTargets: Map<string, { readonly key: string; readonly granularity: string }>;
  scope: readonly unknown[];
  seen: Set<string>;
  hits: number;
  misses: number;
};

export function createTreeRowReuseV1(): TreeRowReuseV1 {
  return { rows: new Map(), keysByDomId: new Map(), pickTargets: new Map(), scope: [], seen: new Set(), hits: 0, misses: 0 };
}

export function sameSignatureV1(left: readonly unknown[], right: readonly unknown[]): boolean {
  if (left.length !== right.length) return false;
  for (let index = 0; index < left.length; index += 1) if (!Object.is(left[index], right[index])) return false;
  return true;
}

/** 🚦 Opens one walk: a changed scope (store, root record, context, admission, windows) retires everything reused so far. */
export function beginTreeWalkV1(reuse: TreeRowReuseV1, scope: readonly unknown[]): void {
  if (!sameSignatureV1(reuse.scope, scope)) {
    reuse.rows.clear();
    reuse.keysByDomId.clear();
    reuse.pickTargets.clear();
    reuse.scope = scope;
  }
  reuse.seen = new Set();
  reuse.hits = 0;
  reuse.misses = 0;
}

/** ♻️ The previous walk's object for `id` when `signature` is unchanged, otherwise a fresh `build()` remembered for the next walk. */
export function reuseTreeRowV1<T>(reuse: TreeRowReuseV1, id: string, signature: readonly unknown[], build: () => T): T {
  reuse.seen.add(id);
  const previous = reuse.rows.get(id);
  if (previous !== undefined && sameSignatureV1(previous.signature, signature)) {
    reuse.hits += 1;
    return previous.data as T;
  }
  reuse.misses += 1;
  const data = build();
  reuse.rows.set(id, { signature, data });
  return data;
}

/** 🧹️ Closes one walk: rows the walk did not visit leave the cache and the translation tables with it. */
export function endTreeWalkV1(reuse: TreeRowReuseV1): void {
  if (reuse.rows.size === reuse.seen.size) return;
  for (const id of reuse.rows.keys()) if (!reuse.seen.has(id)) reuse.rows.delete(id);
  for (const domId of reuse.keysByDomId.keys()) if (!reuse.seen.has(domId)) reuse.keysByDomId.delete(domId);
  for (const domId of reuse.pickTargets.keys()) if (!reuse.seen.has(domId)) reuse.pickTargets.delete(domId);
}
