/** 👆️ Resolves touch targets in visual stacking order using their intended and expanded bounds. */
export type TouchRect = { readonly left: number; readonly top: number; readonly right: number; readonly bottom: number };
export type TouchCandidate = { readonly id: string; readonly bounds: TouchRect; readonly intended: TouchRect };
const contains = (rect: TouchRect, x: number, y: number): boolean => x >= rect.left && x < rect.right && y >= rect.top && y < rect.bottom;

/** 🎯️ The unique intended hit, or every overlapping touch target when the point is ambiguous. */
export function touchCandidates(candidates: readonly TouchCandidate[], x: number, y: number): readonly string[] {
  const overlapping = candidates.filter((candidate) => contains(candidate.bounds, x, y));
  const intended = overlapping.filter((candidate) => contains(candidate.intended, x, y));
  return (intended.length === 1 ? intended : overlapping).map((candidate) => candidate.id);
}
