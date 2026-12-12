/** 🎯️ Canvas2dHost local selection preview: what a pick, a marquee or a lasso is about to select, read from the layers the host already holds, so the canvas answers in the frame of the release while the app confirms with its own overlay. */
import type { CanvasLayerRecord } from "../🖍️layer-paint/🟦️.ts";

export type LocalPoint = readonly [number, number];

/** 📏️ Screen pixels around a point or a line that still count as a pick. */
export const LOCAL_PICK_TOLERANCE_PX = 8;

const selectable = (layer: CanvasLayerRecord): boolean => layer.id !== undefined && layer.role !== "meta" && layer.role !== "overlay" && (layer as { readonly overlay?: boolean }).overlay !== true;

function center(layer: CanvasLayerRecord): LocalPoint | null {
  return layer.kind === "circle" && layer.x !== undefined && layer.y !== undefined ? [layer.x + (layer.width ?? 0) / 2, layer.y + (layer.height ?? 0) / 2] : null;
}

function segment(layer: CanvasLayerRecord): readonly [LocalPoint, LocalPoint] | null {
  return layer.kind === "line" && layer.x0 !== undefined && layer.y0 !== undefined && layer.x1 !== undefined && layer.y1 !== undefined ? [[layer.x0, layer.y0], [layer.x1, layer.y1]] : null;
}

function distanceToSegment(point: LocalPoint, [a, b]: readonly [LocalPoint, LocalPoint]): number {
  const dx = b[0] - a[0];
  const dy = b[1] - a[1];
  const length = dx * dx + dy * dy;
  const t = length === 0 ? 0 : Math.max(0, Math.min(1, ((point[0] - a[0]) * dx + (point[1] - a[1]) * dy) / length));
  return Math.hypot(point[0] - (a[0] + t * dx), point[1] - (a[1] + t * dy));
}

/** 👆️ The id of the layer under `world`: a point layer first (nearest), else the nearest line, within `toleranceWorld`. */
export function hitLayerAt(layers: readonly CanvasLayerRecord[], world: LocalPoint, toleranceWorld: number): string | null {
  let best: { id: string; rank: number; distance: number } | null = null;
  for (const layer of layers) {
    if (!selectable(layer)) continue;
    const at = center(layer);
    const line = segment(layer);
    const distance = at ? Math.max(0, Math.hypot(world[0] - at[0], world[1] - at[1]) - Math.max(layer.width ?? 0, layer.height ?? 0) / 2) : line ? distanceToSegment(world, line) : Infinity;
    if (distance > toleranceWorld) continue;
    const rank = at ? 0 : 1;
    if (!best || rank < best.rank || (rank === best.rank && distance < best.distance)) best = { id: layer.id!, rank, distance };
  }
  return best?.id ?? null;
}

/** 🔺️ Whether `point` lies inside `polygon` (even-odd). */
export function polygonHolds(polygon: readonly LocalPoint[], point: LocalPoint): boolean {
  let inside = false;
  for (let index = 0, previous = polygon.length - 1; index < polygon.length; previous = index++) {
    const [xi, yi] = polygon[index]!;
    const [xj, yj] = polygon[previous]!;
    if (yi > point[1] !== yj > point[1] && point[0] < ((xj - xi) * (point[1] - yi)) / (yj - yi) + xi) inside = !inside;
  }
  return inside;
}

function crosses(a: LocalPoint, b: LocalPoint, c: LocalPoint, d: LocalPoint): boolean {
  const side = (p: LocalPoint, q: LocalPoint, r: LocalPoint) => Math.sign((q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]));
  return side(a, b, c) !== side(a, b, d) && side(c, d, a) !== side(c, d, b);
}

function segmentTouchesPolygon(a: LocalPoint, b: LocalPoint, polygon: readonly LocalPoint[]): boolean {
  if (polygonHolds(polygon, a) || polygonHolds(polygon, b)) return true;
  return polygon.some((vertex, index) => crosses(a, b, vertex, polygon[(index + 1) % polygon.length]!));
}

/** 🧲️ The ids a drag region would select: `enclosing` (a drag to the right) takes only what lies wholly inside, otherwise whatever the region touches. */
export function layersInPolygon(layers: readonly CanvasLayerRecord[], polygon: readonly LocalPoint[], enclosing: boolean): readonly string[] {
  if (polygon.length < 3) return [];
  const ids: string[] = [];
  for (const layer of layers) {
    if (!selectable(layer)) continue;
    const at = center(layer);
    const line = segment(layer);
    const hit = at ? polygonHolds(polygon, at) : line ? (enclosing ? polygonHolds(polygon, line[0]) && polygonHolds(polygon, line[1]) : segmentTouchesPolygon(line[0], line[1], polygon)) : false;
    if (hit) ids.push(layer.id!);
  }
  return ids;
}

/** 👻️ The pending-selection shapes of `ids` in layer space: a ring around a point layer, a wide stroke over a line. */
export function pendingSelectionShapes(layers: readonly CanvasLayerRecord[], ids: readonly string[]): readonly PendingSelectionShape[] {
  const wanted = new Set(ids);
  const shapes: PendingSelectionShape[] = [];
  for (const layer of layers) {
    if (!layer.id || !wanted.has(layer.id)) continue;
    const at = center(layer);
    const line = segment(layer);
    if (at) shapes.push({ kind: "ring", x: at[0], y: at[1], r: Math.max(layer.width ?? 0, layer.height ?? 0) / 2 + 4 });
    else if (line) shapes.push({ kind: "stroke", x0: line[0][0], y0: line[0][1], x1: line[1][0], y1: line[1][1] });
  }
  return shapes;
}

export type PendingSelectionShape = { readonly kind: "ring"; readonly x: number; readonly y: number; readonly r: number } | { readonly kind: "stroke"; readonly x0: number; readonly y0: number; readonly x1: number; readonly y1: number };

/** 🖌️ Paints the pending selection in layer space (the caller applied the camera transform). */
export function drawPendingSelection(ctx: CanvasRenderingContext2D, shapes: readonly PendingSelectionShape[], zoom: number, stroke: string): void {
  ctx.save();
  ctx.strokeStyle = stroke;
  ctx.lineWidth = 3 / zoom;
  ctx.setLineDash([]);
  for (const shape of shapes) {
    ctx.beginPath();
    if (shape.kind === "ring") ctx.arc(shape.x, shape.y, shape.r, 0, Math.PI * 2);
    else {
      ctx.moveTo(shape.x0, shape.y0);
      ctx.lineTo(shape.x1, shape.y1);
    }
    ctx.stroke();
  }
  ctx.restore();
}
