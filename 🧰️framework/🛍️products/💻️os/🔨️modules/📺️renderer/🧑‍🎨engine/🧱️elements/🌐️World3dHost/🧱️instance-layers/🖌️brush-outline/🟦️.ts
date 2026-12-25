/** 🖌️ The footprint of a texture brush on a model: the brush is a circle or a square in texture space, and the triangle under the pointer maps it onto the surface. */

export type WorldPaintBrush = {
  /** 📏️ Half the brush width as a share of the texture side. */
  readonly radius: number;
  readonly square: boolean;
};

type Point = readonly [number, number, number];

export const BRUSH_OUTLINE_POINTS = 48;

const corner = (index: number, square: boolean): readonly [number, number] => {
  const angle = (2 * Math.PI * (index + 0.5)) / BRUSH_OUTLINE_POINTS;
  const [x, y] = [Math.cos(angle), Math.sin(angle)];
  const reach = square ? Math.max(Math.abs(x), Math.abs(y)) : 1;
  return [x / reach, y / reach];
};

/** 🧭️ Writes the outline of `brush` around `at`, a point of the triangle `points` with texture corners `uvs`, into `target`; false for a triangle without texture area. */
export function writeBrushOutline(target: Float32Array, brush: WorldPaintBrush, at: Point, points: readonly [Point, Point, Point], uvs: readonly [readonly [number, number], readonly [number, number], readonly [number, number]]): boolean {
  const [a, b, c] = uvs;
  const [u1, v1, u2, v2] = [b[0] - a[0], b[1] - a[1], c[0] - a[0], c[1] - a[1]];
  const area = u1 * v2 - u2 * v1;
  if (Math.abs(area) < 1e-12) return false;
  const along = (axis: number, first: number, second: number) => (points[1][axis]! - points[0][axis]!) * first + (points[2][axis]! - points[0][axis]!) * second;
  for (let index = 0; index < BRUSH_OUTLINE_POINTS; index += 1) {
    const [x, y] = corner(index, brush.square);
    const [u, v] = [x * brush.radius, y * brush.radius];
    const [first, second] = [(u * v2 - v * u2) / area, (v * u1 - u * v1) / area];
    for (let axis = 0; axis < 3; axis += 1) target[index * 3 + axis] = at[axis]! + along(axis, first, second);
  }
  return true;
}
