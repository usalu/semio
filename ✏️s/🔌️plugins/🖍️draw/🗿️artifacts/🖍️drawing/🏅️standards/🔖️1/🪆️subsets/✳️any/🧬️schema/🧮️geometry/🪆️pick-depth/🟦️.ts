/** 🪆️ Which layer a canvas pick means in a nested document; twin of the Rust module. */

/** 🎯️ The leaf when `deep`, else the child of `context` on the chain, else the top-level layer. */
export function picked(chain: readonly string[], context: string | null, deep: boolean): string | null {
  if (deep) return chain.at(-1) ?? null;
  const at = context === null ? -1 : chain.indexOf(context);
  return (at >= 0 ? chain[at + 1] : undefined) ?? chain[0] ?? null;
}

/** 🫥️ The candidate under `current`, topmost first, wrapping to the top. */
export function below(candidates: readonly string[], current: string | null): string | null {
  const unique = [...new Set(candidates)];
  const at = current === null ? -1 : unique.indexOf(current);
  return unique[at < 0 ? 0 : (at + 1) % unique.length] ?? null;
}

/** 🔁️ The sibling after `current` (before it when `backwards`), wrapping. */
export function step(siblings: readonly string[], current: string | null, backwards: boolean): string | null {
  const at = current === null ? -1 : siblings.indexOf(current);
  if (at < 0) return siblings.at(backwards ? -1 : 0) ?? null;
  return siblings[(at + (backwards ? siblings.length - 1 : 1)) % siblings.length] ?? null;
}
