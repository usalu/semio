/** 🎯️ Canvas2dHost local selection preview: what a pick, a marquee or a lasso is about to select, read from the layers the host already holds, so the canvas answers in the frame of the release while the app confirms with its own overlay. */
import type { MergeMode } from "@semio-tech/framework";
import type { CanvasLayerRecord } from "../🖍️layer-paint/🟦️.ts";

export type LocalPoint = readonly [number, number];
type TextInkHit = (layer: CanvasLayerRecord, world: LocalPoint) => boolean;

/** 📏️ Screen pixels around a point or a line that still count as a pick. */
export const LOCAL_PICK_TOLERANCE_PX = 8;

const selectable = (layer: CanvasLayerRecord): boolean => layer.id !== undefined && layer.role !== "meta" && layer.role !== "overlay" && layer.viewportAnchored !== true && (layer as { readonly overlay?: boolean }).overlay !== true;


type MatteEntry = { readonly layer: CanvasLayerRecord; readonly depth: number };
type MatteScope = { readonly mode: string; readonly entries: MatteEntry[] };
type MatteIndex = ReadonlyMap<string, MatteScope>;
const matteIndices = new WeakMap<readonly CanvasLayerRecord[], MatteIndex>();

function matteIndex(layers: readonly CanvasLayerRecord[]): MatteIndex {
  const cached = matteIndices.get(layers);
  if (cached) return cached;
  const scopes = new Map<string, MatteScope>();
  for (const layer of layers) {
    const groups = layer.groups ?? [];
    for (let depth = 1; depth < groups.length; depth++) {
      const group = groups[depth]!;
      if (group.blendMode !== "maskAlpha" && group.blendMode !== "maskLuminance") continue;
      const parent = groups[depth - 1]!.id;
      let scope = scopes.get(parent);
      if (!scope) scopes.set(parent, scope = {mode: group.blendMode, entries: []});
      scope.entries.push({layer, depth});
    }
  }
  matteIndices.set(layers, scopes);
  return scopes;
}

function mattePaintVisible(color: readonly number[] | undefined, mode: string): boolean {
  if (!color || color.length < 3) return true;
  return (color[3] ?? 1) > 0 && (mode !== "maskLuminance" || color[0]! > 0 || color[1]! > 0 || color[2]! > 0);
}

function matteGeometryHolds(layer: CanvasLayerRecord, world: LocalPoint, mode: string): boolean {
  if (layer.image || layer.text) return true;
  if (layer.segments?.length) {
    const fill = !!layer.fill && (layer.fill.kind !== undefined && layer.fill.kind !== "solid" || mattePaintVisible(layer.fill.color, mode));
    const stroke = !!layer.stroke && layer.stroke.width !== 0 && (layer.stroke.paint !== undefined || mattePaintVisible(layer.stroke.color, mode));
    if (!fill && !stroke) return false;
    if (layer.segments.some(segment => segment.kind === "arc")) return true;
    return pathHolds(layer, world, 0, {fill, stroke});
  }
  if (layer.kind === "circle" && layer.x !== undefined && layer.y !== undefined) {
    const [a = 1, b = 0, c = 0, d = 1, e = 0, f = 0] = layer.transform ?? [];
    const determinant = a * d - b * c;
    if (!determinant) return true;
    const x = world[0] - e, y = world[1] - f;
    const px = (d * x - c * y) / determinant, py = (a * y - b * x) / determinant;
    const width = layer.width ?? 0, height = layer.height ?? 0;
    return Math.hypot(px - layer.x - width / 2, py - layer.y - height / 2) <= Math.min(width, height) / 2;
  }
  return true;
}

function matteCovers(index: MatteIndex, id: string, world: LocalPoint | undefined, visited: Set<string>, memo: Map<string, boolean>): boolean {
  const known = memo.get(id);
  if (known !== undefined) return known;
  const scope = index.get(id);
  if (!scope || visited.has(id)) return true;
  visited.add(id);
  const covered = scope.entries.some(({layer, depth}) => {
    const groups = layer.groups ?? [];
    if (layer.visible === false || (layer.opacity ?? 1) <= 0 || groups.some(group => group.opacity <= 0)) return false;
    const children = groups.slice(depth + 1);
    if (children.some(group => group.blendMode === "maskAlpha" || group.blendMode === "maskLuminance")) return false;
    if (world && !matteGeometryHolds(layer, world, scope.mode)) return false;
    return children.every(group => matteCovers(index, group.id, world, visited, memo));
  });
  visited.delete(id);
  memo.set(id, covered);
  return covered;
}

function localVisibility(layers: readonly CanvasLayerRecord[], world?: LocalPoint): (layer: CanvasLayerRecord) => boolean {
  const index = matteIndex(layers), memo = new Map<string, boolean>(), visited = new Set<string>();
  return layer => {
    const groups = layer.groups ?? [];
    return layer.visible !== false && (layer.opacity ?? 1) > 0 && !groups.some(group => group.opacity <= 0 || group.blendMode === "maskAlpha" || group.blendMode === "maskLuminance" || !matteCovers(index, group.id, world, visited, memo));
  };
}

/** ⭕️ The centre of a point layer in layer space, `null` for any other layer. */
export function center(layer: CanvasLayerRecord): LocalPoint | null {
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
  return nearbyLayers(layers, world, toleranceWorld)[0] ?? null;
}

function nearbyLayers(layers: readonly CanvasLayerRecord[], world: LocalPoint, toleranceWorld: number, visible = localVisibility(layers, world)): string[] {
  const near: { id: string; rank: number; distance: number }[] = [];
  for (const layer of layers) {
    if (!selectable(layer) || !visible(layer)) continue;
    const at = center(layer);
    const line = segment(layer);
    const distance = at ? Math.max(0, Math.hypot(world[0] - at[0], world[1] - at[1]) - Math.max(layer.width ?? 0, layer.height ?? 0) / 2) : line ? distanceToSegment(world, line) : Infinity;
    if (distance <= toleranceWorld) near.push({ id: layer.id!, rank: at ? 0 : 1, distance });
  }
  return near.sort((one, other) => one.rank - other.rank || one.distance - other.distance).map(({ id }) => id);
}

/** 🗂️ Every record id under `world` without repeats: points and lines nearest first, then paths from the top down. */
export function hitLayersAt(layers: readonly CanvasLayerRecord[], world: LocalPoint, toleranceWorld: number): string[] {
  const visible = localVisibility(layers, world);
  const paths = layers.filter((layer) => visible(layer) && pathHolds(layer, world, toleranceWorld)).map((layer) => layer.id!);
  return [...new Set([...nearbyLayers(layers, world, toleranceWorld, visible), ...paths.reverse()])];
}

/** 🧹️ The pick a pointer's context menu makes on empty canvas before it opens: none selected, so that the menu is the canvas's own. `null` when the pointer is on an item, nothing is selected, the menu came from the keyboard, or the app offers no menu (`offersMenu`). */
export async function canvasContextClearV1(target: { readonly pick?: { readonly domainId: string }; readonly hits: readonly unknown[]; readonly selection: readonly { readonly ids: readonly string[] }[] }, pointed: boolean, offersMenu: () => Promise<boolean>): Promise<{ readonly action: "interactionSelect"; readonly args: { readonly domainId: string; readonly targets: "[]"; readonly merge: "replace"; readonly method: "pick" } } | null> {
  if (!pointed || !target.pick || target.hits.length > 0 || !target.selection.some((group) => group.ids.length > 0) || !(await offersMenu())) return null;
  return { action: "interactionSelect", args: { domainId: target.pick.domainId, targets: "[]", merge: "replace", method: "pick" } };
}

/** 🖱️ Whether the app leaves selecting by click to the host (`pickSelect` with a `pick` domain on its meta layer). */
export function picksOnClick(layers: readonly CanvasLayerRecord[]): boolean {
  const meta = layers.find((record) => record.role === "meta");
  return meta?.pickSelect === true && meta.pick !== undefined;
}

/** 🎯️ The `interactionSelect` arguments of a primary click under `world`: the topmost target there by `pickId` (else its own id), no target over empty canvas; `null` when the host does not select on this canvas. */
export function pickSelectArgs(layers: readonly CanvasLayerRecord[], world: LocalPoint, toleranceWorld: number, merge: MergeMode, textInkHit?: TextInkHit): { readonly domainId: string; readonly targets: string; readonly merge: MergeMode; readonly method: "pick" } | null {
  const pick = picksOnClick(layers) ? layers.find((record) => record.role === "meta")!.pick! : undefined;
  if (!pick) return null;
  const visible = localVisibility(layers, world);
  const hit = nearbyLayers(layers, world, toleranceWorld, visible)[0] ?? layers.findLast(layer =>
    visible(layer) && (pathHolds(layer, world, toleranceWorld) || (layer.text && selectable(layer) && textInkHit?.(layer, world))))?.id;
  return pickArgs(layers, hit === undefined ? [] : [hit], merge);
}

/** 🆔️ The selection target a layer stands for: its `pickId`, else its own id. */
export function pickTargetId(layers: readonly CanvasLayerRecord[], id: string): string {
  return layers.find((layer) => layer.id === id)?.pickId ?? id;
}

/** 🧺️ The `interactionSelect` arguments that select the targets of the layers `ids`; `null` when the host does not select on this canvas. */
export function pickArgs(layers: readonly CanvasLayerRecord[], ids: readonly string[], merge: MergeMode): { readonly domainId: string; readonly targets: string; readonly merge: MergeMode; readonly method: "pick" } | null {
  const pick = picksOnClick(layers) ? layers.find((record) => record.role === "meta")!.pick! : undefined;
  if (!pick) return null;
  const targets = [...new Set(ids.map((id) => pickTargetId(layers, id)))].map((id) => ({ granularity: pick.granularity, id }));
  return { domainId: pick.domainId, targets: JSON.stringify(targets), merge, method: "pick" };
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
  const visible = localVisibility(layers);
  for (const layer of layers) {
    if (!selectable(layer) || !visible(layer)) continue;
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

const CURVE_STEPS = 16;

const contourCache = new WeakMap<CanvasLayerRecord, LocalPoint[][]>();

/** 🪡️ The world-space polylines of a record's `segments` under its `transform`; an arc counts as its chord. */
function contours(layer: CanvasLayerRecord): LocalPoint[][] {
  const cached = contourCache.get(layer);
  if (cached) return cached;
  const [a = 1, b = 0, c = 0, d = 1, e = 0, f = 0] = layer.transform ?? [];
  const world = (p: readonly [number, number]): LocalPoint => [a * p[0] + c * p[1] + e, b * p[0] + d * p[1] + f];
  const result: LocalPoint[][] = [];
  let line: LocalPoint[] = [];
  let at: readonly [number, number] = [0, 0];
  for (const segment of layer.segments ?? []) {
    if (segment.kind === "close") {
      if (line.length) line.push(line[0]!);
      continue;
    }
    const to = segment.to as readonly [number, number];
    if (segment.kind === "move") result.push((line = [world(to)]));
    else {
      if (!line.length) result.push((line = [world(at)]));
      const controls = segment.kind === "quad" ? [segment.ctrl] : segment.kind === "cubic" ? [segment.ctrl1, segment.ctrl2] : [];
      const points = [at, ...controls, to] as readonly (readonly [number, number])[];
      const steps = controls.length ? CURVE_STEPS : 1;
      for (let step = 1; step <= steps; step++) {
        let rest = points;
        while (rest.length > 1) rest = rest.slice(1).map((next, index) => [rest[index]![0] + (next[0] - rest[index]![0]) * (step / steps), rest[index]![1] + (next[1] - rest[index]![1]) * (step / steps)] as const);
        line.push(world(rest[0]!));
      }
    }
    at = to;
  }
  contourCache.set(layer, result);
  return result;
}

/** 🧿️ The id of the topmost path record under `world`: inside its filled area, or within half its stroke width plus `toleranceWorld` of its outline. */
export function pathHitLayerAt(layers: readonly CanvasLayerRecord[], world: LocalPoint, toleranceWorld: number): string | null {
  const visible = localVisibility(layers, world);
  return layers.findLast((layer) => visible(layer) && pathHolds(layer, world, toleranceWorld))?.id ?? null;
}

function pathHolds(layer: CanvasLayerRecord, world: LocalPoint, toleranceWorld: number, matte?: {readonly fill: boolean; readonly stroke: boolean}): boolean {
  if ((!matte && !selectable(layer)) || layer.visible === false || !layer.segments?.length) return false;
  const lines = contours(layer);
  const [a = 1, b = 0, c = 0, d = 1] = layer.transform ?? [];
  const reach = toleranceWorld + (layer.stroke?.width ?? 0) / 2 * (matte ? Math.hypot(a, b, c, d) : 1);
  if ((!matte || matte.stroke) && lines.some((line) => line.some((point, at) => at > 0 && distanceToSegment(world, [line[at - 1]!, point]) <= reach))) return true;
  if (!(matte?.fill ?? !!layer.fill)) return false;
  let winding = 0;
  let crossings = 0;
  for (const line of lines) {
    for (let at = 0, previous = line.length - 1; at < line.length; previous = at++) {
      const [xi, yi] = line[at]!;
      const [xj, yj] = line[previous]!;
      if (yi > world[1] !== yj > world[1] && world[0] < ((xj - xi) * (world[1] - yi)) / (yj - yi) + xi) {
        crossings++;
        winding += yi > yj ? 1 : -1;
      }
    }
  }
  return (layer as { readonly fillRule?: string }).fillRule === "evenodd" ? crossings % 2 === 1 : winding !== 0;
}
