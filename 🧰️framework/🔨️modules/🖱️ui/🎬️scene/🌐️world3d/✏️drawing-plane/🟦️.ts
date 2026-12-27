/** 📦️ Merges the world and drawing-plane bounds for camera framing. */
export type WorldDrawingBoundsV1 = readonly [readonly [number, number, number], readonly [number, number, number]];

/** 🌐️ Returns the enclosing box, or null when no bounds have arrived. */
export function mergeWorldDrawingBoundsV1(base: WorldDrawingBoundsV1 | null, drawings: readonly WorldDrawingBoundsV1[]): WorldDrawingBoundsV1 | null {
  const bounds = base ? [base, ...drawings] : drawings;
  if (!bounds.length) return null;
  const low: [number, number, number] = [Infinity, Infinity, Infinity];
  const high: [number, number, number] = [-Infinity, -Infinity, -Infinity];
  for (const [minimum, maximum] of bounds) for (let axis = 0; axis < 3; axis++) {
    low[axis] = Math.min(low[axis]!, minimum[axis]!);
    high[axis] = Math.max(high[axis]!, maximum[axis]!);
  }
  return [low, high];
}

export type WorldDrawingBounds = WorldDrawingBoundsV1;
export type WorldDrawingRect = readonly [number, number, number, number];
type WorldDrawingVector = readonly [number, number, number];
export type WorldDrawingPlane = Readonly<{ id: string; interactionId: string; origin: WorldDrawingVector; axisX: WorldDrawingVector; axisY: WorldDrawingVector; layers: readonly Record<string, unknown>[]; bounds?: WorldDrawingRect; label?: string }>;

/** 📐️ Recognizes finite, nonempty drawing-space rectangles. */
export function isWorldDrawingRectV1(value: unknown): value is WorldDrawingRect {
  return Array.isArray(value) && value.length === 4 && value.every(Number.isFinite) && value[2] > value[0] && value[3] > value[1];
}

function vector(value: unknown): value is WorldDrawingVector {
  return Array.isArray(value) && value.length === 3 && value.every(Number.isFinite);
}

/** 🖼️ Reads finite, nondegenerate drawing planes from a retained world scene. */
export function worldDrawingPlanesV1(json: string | null | undefined): WorldDrawingPlane[] {
  if (!json) return [];
  let value: unknown;
  try { value = JSON.parse(json); } catch { return []; }
  if (!Array.isArray(value)) return [];
  return value.flatMap((row: unknown) => {
    if (!row || typeof row !== "object" || Array.isArray(row)) return [];
    const p = row as Record<string, unknown>;
    if (typeof p.id !== "string" || !p.id || (p.interactionId !== undefined && (typeof p.interactionId !== "string" || !p.interactionId)) || !vector(p.origin) || !vector(p.axisX) || !vector(p.axisY) || !Array.isArray(p.layers) || !p.layers.every(layer => layer && typeof layer === "object" && !Array.isArray(layer)) || (p.bounds !== undefined && !isWorldDrawingRectV1(p.bounds)) || (p.label !== undefined && typeof p.label !== "string")) return [];
    const x = p.axisX, y = p.axisY;
    const sx = Math.max(...x.map(Math.abs)), sy = Math.max(...y.map(Math.abs));
    if (!sx || !sy) return [];
    const a = x.map(n => n / sx), b = y.map(n => n / sy);
    if (!(Math.hypot(a[1]! * b[2]! - a[2]! * b[1]!, a[2]! * b[0]! - a[0]! * b[2]!, a[0]! * b[1]! - a[1]! * b[0]!) > 0)) return [];
    return [{ id: p.id, interactionId: p.interactionId ?? p.id, origin: p.origin, axisX: x, axisY: y, layers: p.layers, ...(p.bounds === undefined ? {} : { bounds: p.bounds }), ...(p.label === undefined ? {} : { label: p.label }) } as WorldDrawingPlane];
  });
}

/** 🌐️ Projects the four drawing rectangle corners into world coordinates. */
export function worldDrawingCornersV1(plane: WorldDrawingPlane, rect: WorldDrawingRect): [WorldDrawingVector, WorldDrawingVector, WorldDrawingVector, WorldDrawingVector] {
  const point = (x: number, y: number): WorldDrawingVector => [0, 1, 2].map(i => plane.origin[i]! + x * plane.axisX[i]! + y * plane.axisY[i]!) as unknown as WorldDrawingVector;
  const [left, top, right, bottom] = rect;
  return [point(left, top), point(right, top), point(right, bottom), point(left, bottom)];
}
