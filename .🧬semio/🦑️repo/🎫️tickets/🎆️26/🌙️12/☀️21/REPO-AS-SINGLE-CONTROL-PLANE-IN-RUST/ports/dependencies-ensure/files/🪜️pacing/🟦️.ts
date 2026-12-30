/** 🪜️ The pure laws of a dependency synchronization that must be fast, keep what it finished and never start unasked.
 * @see ./🧪️tests/🔣️.json */
export type PublicationSelectionV1 = Readonly<{ kind: "all" }> | Readonly<{ kind: "scope"; owner: string }> | Readonly<{ kind: "scopes"; owners: readonly string[] }>;

const bytewise = (left: string, right: string): number => Buffer.compare(Buffer.from(left), Buffer.from(right));

/** 🪜️ One step per scope, the root first, each published on its own (the producer adds the providers of a scope), then the whole selection, which reuses every step. */
export function javascriptDependencyPublicationStepsV1(selection: PublicationSelectionV1, declared: readonly string[]): readonly PublicationSelectionV1[] {
  const named = selection.kind === "all" ? declared : selection.kind === "scope" ? [selection.owner] : selection.owners;
  const owners = [...new Set(named)].sort((left, right) => (left === "." ? -1 : right === "." ? 1 : bytewise(left, right)));
  if (owners.length <= 1) return [selection];
  return [...owners.map((owner) => Object.freeze({ kind: "scopes" as const, owners: Object.freeze([owner]) })), selection];
}

/** 🚰️ Observes cancellation at every call and the whole custody at most once per interval, for walks that ask once per directory entry. */
export function pacedCustodyCheckV1(custody: () => void, signal: AbortSignal, intervalMilliseconds = 100, now: () => number = () => performance.now()): () => void {
  let next = -Infinity;
  return () => {
    signal.throwIfAborted();
    const at = now();
    if (at < next) return;
    custody();
    next = at + intervalMilliseconds;
  };
}

/** ⏳️ The message of a scope refused for room, found anywhere in an error chain: a synchronization that meets it is later, not failed. */
export function javascriptDependencyLaterV1(error: unknown, depth = 0): string | undefined {
  if (depth > 8 || error === null || typeof error !== "object") return undefined;
  const row = error as { message?: unknown; cause?: unknown; errors?: unknown };
  if ((row.cause as { purpose?: unknown } | undefined)?.purpose === "dependency-admission-refusal") return String(row.message);
  for (const next of [row.cause, ...(Array.isArray(row.errors) ? row.errors : [])]) {
    const found = javascriptDependencyLaterV1(next, depth + 1);
    if (found !== undefined) return found;
  }
  return undefined;
}
