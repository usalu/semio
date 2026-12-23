/** 🔄️ TypeScript twin of the mirrors and quarter turns about the centre of a selection's common world bounds. */
import { drawingMatrixToTransform, drawingTransformToMatrix } from "../../../../🧬️schema/🧮️geometry/↗️affine/🟦️.ts";
import type { DrawingTransform } from "../../../../🧬️schema/🧬️mutations/🟦️.ts";

export type Matrix = [number, number, number, number, number, number];
export type Orientation = "flipHorizontal" | "flipVertical" | "rotateLeft90" | "rotateRight90";

/** ✖️ Composes `a` after `b`. */
export function compose(a: Matrix, b: Matrix): Matrix {
  return [a[0] * b[0] + a[2] * b[1], a[1] * b[0] + a[3] * b[1], a[0] * b[2] + a[2] * b[3], a[1] * b[2] + a[3] * b[3], a[0] * b[4] + a[2] * b[5] + a[4], a[1] * b[4] + a[3] * b[5] + a[5]];
}

/** 🧭️ The world matrix of `operation` about the centre of `[x, y, width, height]`; y grows downwards, so right is clockwise on screen. */
export function orientation(operation: Orientation, [x, y, width, height]: readonly [number, number, number, number]): Matrix {
  const cx = x + width / 2, cy = y + height / 2;
  const matrices: Record<Orientation, Matrix> = {
    flipHorizontal: [-1, 0, 0, 1, 2 * cx, 0],
    flipVertical: [1, 0, 0, -1, 0, 2 * cy],
    rotateRight90: [0, 1, -1, 0, cx + cy, cy - cx],
    rotateLeft90: [0, -1, 1, 0, cx - cy, cx + cy],
  };
  return matrices[operation];
}

/** ↗️ The local transform that shows `local`, under the ancestor matrix `parent`, moved by the world matrix `world`; `null` when the ancestor is singular. */
export function reorient(local: DrawingTransform, parent: Matrix, world: Matrix): DrawingTransform | null {
  const [a, b, c, d, e, f] = parent, determinant = a * d - b * c;
  if (determinant === 0 || !Number.isFinite(determinant)) return null;
  const inverted: Matrix = [d / determinant, -b / determinant, -c / determinant, a / determinant, (c * f - d * e) / determinant, (b * e - a * f) / determinant];
  const matrix = compose(inverted, compose(world, compose(parent, drawingTransformToMatrix(local))));
  return matrix.every(Number.isFinite) ? drawingMatrixToTransform(matrix) : null;
}
