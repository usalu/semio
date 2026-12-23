/** 🫥️ Which points of a surface the eye sees, for marquee selection of visible components only — the twin of the wgpu world's `WorldOcclusion`.
 *
 * 🧫️ Pinned by `🧫️fixtures/🫥️occlusion.json`.
 */

export type WorldPoint = readonly [number, number, number];

/** 👁️ Where rays start: a perspective eye, or the gaze of a parallel camera. */
export type WorldOcclusionViewV1 = { readonly eye: WorldPoint } | { readonly direction: WorldPoint };

/** 🖥️ A point on screen, `null` behind the camera. */
export type WorldScreenProjectionV1 = (point: WorldPoint) => readonly [number, number] | null;

const CELLS = 48;
const TOLERANCE = 1e-4;

const subtract = (a: WorldPoint, b: WorldPoint): [number, number, number] => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross = (a: WorldPoint, b: WorldPoint): [number, number, number] => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dot = (a: WorldPoint, b: WorldPoint) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

function hits(origin: WorldPoint, ray: WorldPoint, corners: readonly number[], at: number): boolean {
  const a: WorldPoint = [corners[at]!, corners[at + 1]!, corners[at + 2]!];
  const first = subtract([corners[at + 3]!, corners[at + 4]!, corners[at + 5]!], a);
  const second = subtract([corners[at + 6]!, corners[at + 7]!, corners[at + 8]!], a);
  const normal = cross(ray, second);
  const determinant = dot(first, normal);
  if (Math.abs(determinant) < 1e-12) return false;
  const offset = subtract(origin, a);
  const u = dot(offset, normal) / determinant;
  const across = cross(offset, first);
  const v = dot(ray, across) / determinant;
  const t = dot(second, across) / determinant;
  return u >= -1e-9 && v >= -1e-9 && u + v <= 1 + 1e-9 && t > TOLERANCE && t < 1 - TOLERANCE;
}

/** 🧱️ Bins the triangles (nine numbers each) by the screen cells they cover, and answers per point whether no triangle hides it. */
export function worldOcclusionV1(corners: readonly number[], project: WorldScreenProjectionV1, size: readonly [number, number], view: WorldOcclusionViewV1): (point: WorldPoint) => boolean {
  const cells = new Map<number, number[]>();
  const everywhere: number[] = [];
  const cell = (value: number, extent: number) => Math.max(0, Math.min(CELLS - 1, Math.floor((value / Math.max(1, extent)) * CELLS)));
  for (let at = 0; at + 8 < corners.length; at += 9) {
    const screen = [0, 3, 6].map((corner) => project([corners[at + corner]!, corners[at + corner + 1]!, corners[at + corner + 2]!]));
    if (screen.some((point) => point === null)) {
      everywhere.push(at);
      continue;
    }
    const xs = screen.map((point) => point![0]);
    const ys = screen.map((point) => point![1]);
    for (let row = cell(Math.min(...ys), size[1]); row <= cell(Math.max(...ys), size[1]); row += 1) {
      for (let column = cell(Math.min(...xs), size[0]); column <= cell(Math.max(...xs), size[0]); column += 1) {
        const key = row * CELLS + column;
        const bucket = cells.get(key);
        if (bucket) bucket.push(at);
        else cells.set(key, [at]);
      }
    }
  }
  const reach = 2 * corners.reduce((far, value) => Math.max(far, Math.abs(value)), 1) * Math.sqrt(3);
  return (point) => {
    const screen = project(point);
    if (!screen) return false;
    const gaze = "direction" in view ? view.direction : subtract(point, view.eye);
    const length = Math.hypot(...gaze) || 1;
    const origin: WorldPoint = "eye" in view ? view.eye : subtract(point, [(gaze[0] / length) * reach, (gaze[1] / length) * reach, (gaze[2] / length) * reach]);
    const ray = subtract(point, origin);
    const hidden = (at: number) => hits(origin, ray, corners, at);
    return !(cells.get(cell(screen[1], size[1]) * CELLS + cell(screen[0], size[0]))?.some(hidden) || everywhere.some(hidden));
  };
}
