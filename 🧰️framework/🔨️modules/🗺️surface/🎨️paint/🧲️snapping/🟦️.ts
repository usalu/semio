/** 🧲️ Snapping of a document point to guides, canvas edges and centre, layer edges and the grid; the twin of `🦀️.rs`. */

export const SNAP_SCREEN_TOLERANCE = 8;

export type GuideAxis = "horizontal" | "vertical";
export type Guide = Readonly<{ axis: GuideAxis; position: number }>;
export type SnapBox = Readonly<{ x: number; y: number; width: number; height: number }>;
export type SnapScene = Readonly<{ canvas?: SnapBox | null; guides?: readonly Guide[]; layers?: readonly SnapBox[]; grid?: number | null }>;
export type SnapPoint = readonly [number, number];
export type Snapped = Readonly<{ point: [number, number]; lines: [number | null, number | null] }>;

/** 🧭️ The coordinate (`0` for x, `1` for y) a guide of an axis fixes. */
export const guideCoordinate = (axis: GuideAxis): 0 | 1 => (axis === "horizontal" ? 1 : 0);

/** 🏗️ Collects the lines of a scene at one zoom; `resolve` reports the lines used, `snap` is the gesture hook. */
export function createSnapper(scene: SnapScene, zoom: number) {
  const lines: [number[], number[]] = [[], []];
  for (const guide of scene.guides ?? []) lines[guideCoordinate(guide.axis)].push(guide.position);
  const canvas = scene.canvas;
  if (canvas) {
    lines[0].push(canvas.x, canvas.x + canvas.width / 2, canvas.x + canvas.width);
    lines[1].push(canvas.y, canvas.y + canvas.height / 2, canvas.y + canvas.height);
  }
  for (const layer of scene.layers ?? []) {
    lines[0].push(layer.x, layer.x + layer.width);
    lines[1].push(layer.y, layer.y + layer.height);
  }
  const grid = scene.grid != null && scene.grid > 0 ? scene.grid : null;
  const tolerance = SNAP_SCREEN_TOLERANCE / Math.max(zoom, Number.EPSILON);
  const nearestOf = (value: number, coordinate: 0 | 1): number | null => {
    let best: number | null = null;
    let nearest = Infinity;
    const candidates = grid === null ? lines[coordinate] : [...lines[coordinate], Math.floor(value / grid + 0.5) * grid];
    for (const line of candidates) {
      const distance = Math.abs(line - value);
      if (distance <= tolerance && distance < nearest) {
        nearest = distance;
        best = line;
      }
    }
    return best;
  };
  const resolve = (point: SnapPoint): Snapped => {
    const caught: [number | null, number | null] = [nearestOf(point[0], 0), nearestOf(point[1], 1)];
    return { point: [caught[0] ?? point[0], caught[1] ?? point[1]], lines: caught };
  };
  return { resolve, snap: (point: SnapPoint): [number, number] => resolve(point).point };
}
