/** 🧭️ A pattern's tile transform `[a, b, c, d, e, f]` (SVG order) as the fields a person edits; twin of the Rust module. */

/** 🧭️ Translate by `x`, `y`, then rotate by `angle`, then skew along x by `skew`, then scale. Angles are degrees. */
export interface PatternPlacement {
  readonly x: number;
  readonly y: number;
  readonly angle: number;
  readonly skew: number;
  readonly scaleX: number;
  readonly scaleY: number;
}

export type PatternTransform = [number, number, number, number, number, number];

const radians = (degrees: number): number => (degrees * Math.PI) / 180;
const degrees = (value: number): number => (value * 180) / Math.PI;

/** ✍️ The transform of a placement; `null` for a value that is not finite, a zero scale or a skew of 90 degrees or more. */
export function composePatternTransform(placement: PatternPlacement): PatternTransform | null {
  const { x, y, angle, skew, scaleX, scaleY } = placement;
  if (![x, y, angle, skew, scaleX, scaleY].every(Number.isFinite) || scaleX === 0 || scaleY === 0 || Math.abs(skew) >= 90) return null;
  const sine = Math.sin(radians(angle));
  const cosine = Math.cos(radians(angle));
  const shear = Math.tan(radians(skew)) * scaleY;
  return [cosine * scaleX, sine * scaleX, cosine * shear - sine * scaleY, sine * shear + cosine * scaleY, x, y];
}

/** 👁️ The placement of an invertible finite transform; a mirrored tile reads as a negative `scaleY`. */
export function decomposePatternTransform(transform: PatternTransform): PatternPlacement | null {
  const [a, b, c, d, x, y] = transform;
  const scaleX = Math.hypot(a, b);
  if (!transform.every(Number.isFinite) || scaleX === 0) return null;
  const sine = b / scaleX;
  const cosine = a / scaleX;
  const scaleY = cosine * d - sine * c;
  if (scaleY === 0) return null;
  return { x, y, angle: degrees(Math.atan2(b, a)), skew: degrees(Math.atan((cosine * c + sine * d) / scaleY)), scaleX, scaleY };
}
