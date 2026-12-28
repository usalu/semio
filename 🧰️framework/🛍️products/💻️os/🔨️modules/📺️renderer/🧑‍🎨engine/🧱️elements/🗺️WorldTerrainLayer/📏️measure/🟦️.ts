/** 📏️ Sampling, distance and elevation profile on the embedded terrain grid, following the drawn triangles. Schema: {@link ./🧬️schema/🔣️.json}. */

export type TerrainMeasurePoint = readonly [longitude: number, latitude: number];

export type TerrainMeasureGrid = {
  readonly bounds: readonly [west: number, south: number, east: number, north: number];
  readonly rowsMillimetres: readonly (readonly number[])[];
  readonly missingSamples?: string;
};

/** 📈️ One straight piece of the profile: start distance, start elevation, end distance, end elevation. */
export type TerrainProfileSegment = readonly [number, number, number, number];

export type TerrainMeasurement = {
  readonly distance: number;
  readonly from: number | null;
  readonly to: number | null;
  readonly difference: number | null;
  readonly slopeDegrees: number | null;
  readonly slopePercent: number | null;
  readonly steepestDegrees: number | null;
  readonly minimum: number | null;
  readonly maximum: number | null;
  readonly ascent: number;
  readonly descent: number;
  readonly uncovered: number;
  readonly profile: readonly TerrainProfileSegment[];
};

export const EARTH_MEAN_RADIUS_METRES = 6_371_008.8;
const TOLERANCE = 1e-9;
const DEGREES = 180 / Math.PI;

/** 🧩️ The embedded grid of a scene payload; `null` for streamed or unreadable terrain. */
export function parseTerrainMeasureGrid(terrainJson: string | undefined): TerrainMeasureGrid | null {
  if (!terrainJson) return null;
  try {
    const grid = (JSON.parse(terrainJson) as { readonly elevationGrid?: Partial<TerrainMeasureGrid> }).elevationGrid;
    const bounds = grid?.bounds;
    const rows = grid?.rowsMillimetres;
    if (!Array.isArray(bounds) || bounds.length !== 4 || !bounds.every(Number.isFinite) || !(bounds[0] < bounds[2] && bounds[1] < bounds[3])) return null;
    const width = rows?.[0]?.length ?? 0;
    if (!Array.isArray(rows) || rows.length < 2 || width < 2 || !rows.every((row) => Array.isArray(row) && row.length === width && row.every(Number.isFinite))) return null;
    return { bounds, rowsMillimetres: rows, ...(typeof grid!.missingSamples === "string" ? { missingSamples: grid!.missingSamples } : {}) };
  } catch {
    return null;
  }
}

/** 🕳️ Whether a north-first grid node carries data; the mask counts from the south. */
export function terrainNodePresent(grid: TerrainMeasureGrid, row: number, column: number): boolean {
  const ordinal = (grid.rowsMillimetres.length - 1 - row) * grid.rowsMillimetres[0]!.length + column;
  const byte = Number.parseInt(grid.missingSamples?.slice(2 * (ordinal >> 3), 2 * (ordinal >> 3) + 2) || "0", 16);
  return (byte & (1 << (ordinal % 8))) === 0;
}

/** 🧭️ A point in north-first cell units, the space the mesh triangles are laid out in. */
export function terrainCellCoordinates({ bounds: [west, south, east, north], rowsMillimetres }: TerrainMeasureGrid, [longitude, latitude]: TerrainMeasurePoint): [number, number] {
  return [(longitude - west) / (east - west) * (rowsMillimetres[0]!.length - 1), (north - latitude) / (north - south) * (rowsMillimetres.length - 1)];
}

type Face = { readonly row: number; readonly column: number; readonly half: 0 | 1 };

/** ⚖️ The corners of a cell half as row and column offsets, and their weights at a position inside the cell. */
function corners({ row, column, half }: Face, [x, y]: readonly [number, number]): readonly (readonly [row: number, column: number, weight: number])[] {
  const u = x - column;
  const v = y - row;
  return half === 0
    ? [[row, column, 1 - u - v], [row + 1, column, v], [row, column + 1, u]]
    : [[row, column + 1, 1 - v], [row + 1, column, 1 - u], [row + 1, column + 1, u + v - 1]];
}

/** 🔺️ The drawn triangle holding a point: cells split along the north-east to south-west diagonal, and a triangle with a missing corner is not drawn. */
function faceAt(grid: TerrainMeasureGrid, at: readonly [number, number]): Face | null {
  const width = grid.rowsMillimetres[0]!.length;
  const height = grid.rowsMillimetres.length;
  const [x, y] = at;
  if (!(x >= -TOLERANCE && x <= width - 1 + TOLERANCE && y >= -TOLERANCE && y <= height - 1 + TOLERANCE)) return null;
  const cells = (value: number, extent: number) => {
    const index = (near: number) => Math.min(Math.max(Math.floor(near), 0), extent - 2);
    return [...new Set([index(value - TOLERANCE), index(value + TOLERANCE)])];
  };
  for (const row of cells(y, height)) {
    for (const column of cells(x, width)) {
      for (const half of [0, 1] as const) {
        const face = { row, column, half };
        if (corners(face, at).every(([r, c, weight]) => weight >= -TOLERANCE && terrainNodePresent(grid, r, c))) return face;
      }
    }
  }
  return null;
}

/** 🪜️ The height in metres of a face's plane at a position. */
function planeElevation(grid: TerrainMeasureGrid, face: Face, at: readonly [number, number]): number {
  const height = grid.rowsMillimetres.length;
  return corners(face, at).reduce((sum, [row, column, weight]) => sum + grid.rowsMillimetres[height - 1 - row]![column]! * weight, 0) / 1_000;
}

/** ⛰️ Elevation in metres on the drawn surface, or `null` outside it and on holes. */
export function terrainElevationAt(grid: TerrainMeasureGrid, point: TerrainMeasurePoint): number | null {
  const at = terrainCellCoordinates(grid, point);
  const face = faceAt(grid, at);
  return face && planeElevation(grid, face, at);
}

/** 📉️ Steepness in degrees of the drawn triangle under a point, or `null` outside the surface and on holes. */
export function terrainSlopeAt(grid: TerrainMeasureGrid, point: TerrainMeasurePoint): number | null {
  const at = terrainCellCoordinates(grid, point);
  const face = faceAt(grid, at);
  if (!face) return null;
  const { bounds: [west, south, east, north], rowsMillimetres } = grid;
  const eastward = (east - west) / (rowsMillimetres[0]!.length - 1) / DEGREES * EARTH_MEAN_RADIUS_METRES * Math.cos(point[1] / DEGREES);
  const southward = (north - south) / (rowsMillimetres.length - 1) / DEGREES * EARTH_MEAN_RADIUS_METRES;
  const origin = planeElevation(grid, face, [face.column, face.row]);
  const gradientEast = (planeElevation(grid, face, [face.column + 1, face.row]) - origin) / eastward;
  const gradientSouth = (planeElevation(grid, face, [face.column, face.row + 1]) - origin) / southward;
  return Math.atan(Math.hypot(gradientEast, gradientSouth)) * DEGREES;
}

/** 🌍️ Great-circle distance in metres on the mean Earth sphere. */
export function terrainDistanceMetres([fromLongitude, fromLatitude]: TerrainMeasurePoint, [toLongitude, toLatitude]: TerrainMeasurePoint): number {
  const haversine = Math.sin((toLatitude - fromLatitude) / DEGREES / 2) ** 2
    + Math.cos(fromLatitude / DEGREES) * Math.cos(toLatitude / DEGREES) * Math.sin((toLongitude - fromLongitude) / DEGREES / 2) ** 2;
  return 2 * EARTH_MEAN_RADIUS_METRES * Math.asin(Math.min(1, Math.sqrt(haversine)));
}

/** ✂️ Fractions of the drawn line where it crosses a grid line or cell diagonal, so the surface is straight between neighbours. */
function breaks(from: readonly [number, number], to: readonly [number, number]): number[] {
  const fractions = [0, 1];
  for (const [start, end] of [[from[0], to[0]], [from[1], to[1]], [from[0] + from[1], to[0] + to[1]]] as const) {
    if (start === end) continue;
    for (let line = Math.ceil(Math.min(start, end)); line <= Math.max(start, end); line += 1) {
      const fraction = (line - start) / (end - start);
      if (fraction > 0 && fraction < 1) fractions.push(fraction);
    }
  }
  return fractions.sort((a, b) => a - b).filter((fraction, index, all) => index === 0 || fraction - all[index - 1]! > TOLERANCE);
}

/** 📐️ Everything between two points, along the straight line the viewport draws between them. */
export function terrainMeasurement(grid: TerrainMeasureGrid, from: TerrainMeasurePoint, to: TerrainMeasurePoint): TerrainMeasurement {
  const distance = terrainDistanceMetres(from, to);
  const start = terrainCellCoordinates(grid, from);
  const end = terrainCellCoordinates(grid, to);
  const at = (fraction: number): [number, number] => [start[0] + (end[0] - start[0]) * fraction, start[1] + (end[1] - start[1]) * fraction];
  const fractions = breaks(start, end);
  const profile: TerrainProfileSegment[] = [];
  let ascent = 0;
  let descent = 0;
  let uncovered = 0;
  let steepest: number | null = null;
  for (let index = 1; index < fractions.length; index += 1) {
    const [a, b] = [fractions[index - 1]!, fractions[index]!];
    const face = faceAt(grid, at((a + b) / 2));
    const length = (b - a) * distance;
    if (!face) {
      uncovered += length;
      continue;
    }
    const [low, high] = [planeElevation(grid, face, at(a)), planeElevation(grid, face, at(b))];
    profile.push([a * distance, low, b * distance, high]);
    ascent += Math.max(high - low, 0);
    descent += Math.max(low - high, 0);
    if (length > 0.01) steepest = Math.max(steepest ?? 0, Math.atan(Math.abs(high - low) / length) * DEGREES);
  }
  const elevations = profile.flatMap(([, a, , b]) => [a, b]);
  const first = terrainElevationAt(grid, from);
  const last = terrainElevationAt(grid, to);
  const difference = first === null || last === null ? null : last - first;
  const slope = difference === null || distance === 0 ? null : difference / distance;
  return {
    distance,
    from: first,
    to: last,
    difference,
    slopeDegrees: slope === null ? null : Math.atan(slope) * DEGREES,
    slopePercent: slope === null ? null : slope * 100,
    steepestDegrees: steepest,
    minimum: elevations.length ? Math.min(...elevations) : null,
    maximum: elevations.length ? Math.max(...elevations) : null,
    ascent,
    descent,
    uncovered,
    profile,
  };
}

/** 🔎️ The profile elevation at a distance, or `null` in a hole. */
export function terrainProfileElevation(profile: readonly TerrainProfileSegment[], distance: number): number | null {
  const segment = profile.find(([a, , b]) => distance >= a - 1e-6 && distance <= b + 1e-6);
  if (!segment) return null;
  const [a, low, b, high] = segment;
  return b > a ? low + (high - low) * Math.min(Math.max((distance - a) / (b - a), 0), 1) : low;
}

/** 📍️ A geographic point in the metres of a grid mesh, whose first vertex is the north-west and whose last is the south-east corner of `grid`. */
export function terrainLocalPoint({ bounds: [west, south, east, north] }: Pick<TerrainMeasureGrid, "bounds">, positions: ArrayLike<number>, [longitude, latitude]: TerrainMeasurePoint): [number, number] {
  const [eastward, southward] = [(longitude - west) / (east - west), (north - latitude) / (north - south)];
  const last = positions.length - 3;
  return [positions[0]! + (positions[last]! - positions[0]!) * eastward, positions[1]! + (positions[last + 1]! - positions[1]!) * southward];
}

/** 🪡️ The pieces of the measured line lying on the drawn surface, two mesh points each. */
export function terrainMeasureLine(grid: TerrainMeasureGrid, positions: ArrayLike<number>, exaggeration: number, from: TerrainMeasurePoint, to: TerrainMeasurePoint): [number, number, number][] {
  const { distance, profile } = terrainMeasurement(grid, from, to);
  if (!(distance > 0)) return [];
  const at = (along: number, elevation: number): [number, number, number] => {
    const fraction = along / distance;
    return [...terrainLocalPoint(grid, positions, [from[0] + (to[0] - from[0]) * fraction, from[1] + (to[1] - from[1]) * fraction]), elevation * exaggeration];
  };
  return profile.flatMap(([start, low, end, high]) => [at(start, low), at(end, high)]);
}

/** ⌨️ Reads typed degrees with a decimal point or comma; `null` when out of range. */
export function parseTerrainDegrees(text: string, limit: 90 | 180): number | null {
  const trimmed = text.trim();
  if (!/^[+-]?(\d+([.,]\d*)?|[.,]\d+)$/u.test(trimmed)) return null;
  const value = Number(trimmed.replace(",", "."));
  return Math.abs(value) <= limit ? value : null;
}
