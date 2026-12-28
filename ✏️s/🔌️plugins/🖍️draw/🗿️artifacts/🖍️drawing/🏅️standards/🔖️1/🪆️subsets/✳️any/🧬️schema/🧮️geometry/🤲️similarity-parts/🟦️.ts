/** 🤲️ A similarity as a scale and a turn about the origin followed by a move; twin of the Rust module. */
export interface SimilarityParts { readonly scale: number; readonly angle: number; readonly offset: [number, number] }

/** 🔍️ The parts of `[a, b, c, d, e, f]`; `null` when it is not finite, mirrors, shears or collapses. */
export function similarityParts(matrix: readonly [number, number, number, number, number, number]): SimilarityParts | null {
  const [a, b, c, d, e, f] = matrix, scale = Math.hypot(a, b), slack = 1e-9 * scale;
  const similar = matrix.every(Number.isFinite) && scale > 0 && Number.isFinite(scale) && Math.abs(a - d) <= slack && Math.abs(b + c) <= slack;
  return similar ? { scale, angle: Math.atan2(b, a), offset: [e, f] } : null;
}
