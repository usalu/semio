/** 📐️ Areas and volumes between the drawn terrain triangles and a reference height, over the whole grid or inside an outline whose edges are straight in longitude and latitude. */
import { EARTH_MEAN_RADIUS_METRES, terrainCellCoordinates, terrainNodePresent, type TerrainMeasureGrid, type TerrainMeasurePoint } from "../🟦️.ts";

export type TerrainSurfaceIntegral = {
  readonly plan: number;
  readonly surface: number;
  readonly above: { readonly area: number; readonly volume: number };
  readonly below: { readonly area: number; readonly volume: number };
};

type Vertex = readonly [x: number, y: number, z: number];

const RADIANS = Math.PI / 180;

/** 🌐️ Square metres a ring encloses on the mean Earth sphere, its edges straight in longitude and latitude. */
export function terrainRingAreaSquareMetres(ring: readonly TerrainMeasurePoint[]): number {
  let sum = 0;
  ring.forEach(([longitude, latitude], index) => {
    const [nextLongitude, nextLatitude] = ring[(index + 1) % ring.length]!;
    const [from, to] = [latitude * RADIANS, nextLatitude * RADIANS];
    const height = Math.abs(to - from) < 1e-12 ? Math.sin(from) : (Math.cos(from) - Math.cos(to)) / (to - from);
    sum += (nextLongitude - longitude) * RADIANS * height;
  });
  return Math.abs(sum) * EARTH_MEAN_RADIUS_METRES ** 2;
}

/** 🎗️ Whether two edges of a closed outline cross, which leaves its area undefined. */
export function terrainRingCrossesItself(ring: readonly TerrainMeasurePoint[]): boolean {
  const turn = (a: TerrainMeasurePoint, b: TerrainMeasurePoint, c: TerrainMeasurePoint) => Math.sign((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]));
  const count = ring.length;
  for (let first = 0; first < count; first += 1) {
    for (let second = first + 2; second < count; second += 1) {
      if (first === 0 && second === count - 1) continue;
      const [a, b, c, d] = [ring[first]!, ring[(first + 1) % count]!, ring[second]!, ring[(second + 1) % count]!];
      if (turn(a, b, c) * turn(a, b, d) < 0 && turn(c, d, a) * turn(c, d, b) < 0) return true;
    }
  }
  return false;
}

function clip(polygon: readonly Vertex[], side: (vertex: Vertex) => number): Vertex[] {
  const kept: Vertex[] = [];
  polygon.forEach((from, index) => {
    const to = polygon[(index + 1) % polygon.length]!;
    const [a, b] = [side(from), side(to)];
    if (a >= 0) kept.push(from);
    if ((a > 0 && b < 0) || (a < 0 && b > 0)) {
      const share = a / (a - b);
      kept.push([from[0] + (to[0] - from[0]) * share, from[1] + (to[1] - from[1]) * share, from[2] + (to[2] - from[2]) * share]);
    }
  });
  return kept;
}

/** 🧮️ Signed area of a polygon and the signed integral of its height above `datum`. */
function moments(polygon: readonly Vertex[], datum: number): readonly [area: number, volume: number] {
  let area = 0;
  let volume = 0;
  const [first] = polygon;
  for (let index = 2; index < polygon.length; index += 1) {
    const [b, c] = [polygon[index - 1]!, polygon[index]!];
    const triangle = ((b[0] - first![0]) * (c[1] - first![1]) - (b[1] - first![1]) * (c[0] - first![0])) / 2;
    area += triangle;
    volume += triangle * ((first![2] + b[2] + c[2]) / 3 - datum);
  }
  return [area, volume];
}

/** 🧵️ The cells an outline's edges run through; every other cell lies wholly inside or outside. */
function edgeCells(ring: readonly (readonly [number, number])[], columns: number, rows: number): Set<number> {
  const cells = new Set<number>();
  ring.forEach((from, index) => {
    const to = ring[(index + 1) % ring.length]!;
    const [top, bottom] = [Math.min(from[1], to[1]), Math.max(from[1], to[1])];
    for (let row = Math.max(Math.floor(top), 0); row <= Math.min(Math.floor(bottom), rows - 1); row += 1) {
      const at = (y: number) => from[1] === to[1] ? [from[0], to[0]] : [from[0] + (to[0] - from[0]) * (Math.min(Math.max(y, top), bottom) - from[1]) / (to[1] - from[1])];
      const span = [...at(row), ...at(row + 1)];
      for (let column = Math.max(Math.floor(Math.min(...span) - 1e-9), 0); column <= Math.min(Math.floor(Math.max(...span) + 1e-9), columns - 1); column += 1) cells.add(row * columns + column);
    }
  });
  return cells;
}

const HALVES = [[[0, 0], [0, 1], [1, 0]], [[1, 0], [0, 1], [1, 1]]] as const;

/** ⛰️ Plan area, surface area and the volumes above and below `reference` of the drawn surface inside `ring`, or of the whole grid. Missing samples are left out. */
export function terrainSurfaceIntegral(grid: TerrainMeasureGrid, ring: readonly TerrainMeasurePoint[] | null, reference: number): TerrainSurfaceIntegral {
  const { bounds: [west, south, east, north], rowsMillimetres } = grid;
  const [columns, rows] = [rowsMillimetres[0]!.length - 1, rowsMillimetres.length - 1];
  const longitudeStep = (east - west) / columns * RADIANS;
  const latitudeStep = (north - south) / rows;
  const outline = ring?.map((point) => terrainCellCoordinates(grid, point));
  const orientation = outline ? Math.sign(outline.reduce((sum, [x, y], index) => {
    const [nextX, nextY] = outline[(index + 1) % outline.length]!;
    return sum + x * nextY - nextX * y;
  }, 0)) : 1;
  const edges = outline ? edgeCells(outline, columns, rows) : null;
  const flatOutline = outline?.map(([x, y]): Vertex => [x, y, 0]);
  let [plan, surface, areaAbove, volumeAbove, areaBelow, volumeBelow] = [0, 0, 0, 0, 0, 0];
  for (let row = 0; row < rows; row += 1) {
    const top = (north - row * latitudeStep) * RADIANS;
    const bottom = (north - (row + 1) * latitudeStep) * RADIANS;
    const cellArea = EARTH_MEAN_RADIUS_METRES ** 2 * longitudeStep * (Math.sin(top) - Math.sin(bottom));
    const height = EARTH_MEAN_RADIUS_METRES * (top - bottom);
    const width = cellArea / height;
    const middle = row + 0.5;
    const crossings = outline ? outline.flatMap((from, index) => {
      const to = outline[(index + 1) % outline.length]!;
      return (from[1] > middle) === (to[1] > middle) ? [] : [from[0] + (to[0] - from[0]) * (middle - from[1]) / (to[1] - from[1])];
    }) : [];
    for (let column = 0; column < columns; column += 1) {
      const cut = edges?.has(row * columns + column) ?? false;
      if (outline && !cut && crossings.filter((x) => x > column + 0.5).length % 2 === 0) continue;
      for (const half of HALVES) {
        if (!half.every(([down, right]) => terrainNodePresent(grid, row + down, column + right))) continue;
        const triangle = half.map(([down, right]): Vertex => [column + right, row + down, rowsMillimetres[rows - row - down]![column + right]! / 1_000]);
        const [a, b, c] = triangle as [Vertex, Vertex, Vertex];
        const determinant = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        const alongX = ((b[2] - a[2]) * (c[1] - a[1]) - (c[2] - a[2]) * (b[1] - a[1])) / determinant;
        const alongY = ((c[2] - a[2]) * (b[0] - a[0]) - (b[2] - a[2]) * (c[0] - a[0])) / determinant;
        const lift = (vertex: Vertex): Vertex => [vertex[0], vertex[1], a[2] + alongX * (vertex[0] - a[0]) + alongY * (vertex[1] - a[1])];
        let piece: readonly Vertex[] = triangle;
        if (cut) {
          let subject: Vertex[] = flatOutline!;
          triangle.forEach((from, index) => {
            const to = triangle[(index + 1) % 3]!;
            subject = clip(subject, (vertex) => Math.sign(determinant) * ((to[0] - from[0]) * (vertex[1] - from[1]) - (to[1] - from[1]) * (vertex[0] - from[0])));
          });
          piece = subject.map(lift);
        }
        const sign = cut ? orientation : Math.sign(determinant);
        const area = moments(piece, 0)[0] * sign * cellArea;
        plan += area;
        surface += area * Math.hypot(1, alongX / width, alongY / height);
        const above = moments(clip(piece, (vertex) => vertex[2] - reference), reference);
        const below = moments(clip(piece, (vertex) => reference - vertex[2]), reference);
        areaAbove += above[0] * sign * cellArea;
        volumeAbove += above[1] * sign * cellArea;
        areaBelow += below[0] * sign * cellArea;
        volumeBelow -= below[1] * sign * cellArea;
      }
    }
  }
  return { plan, surface, above: { area: areaAbove, volume: volumeAbove }, below: { area: areaBelow, volume: volumeBelow } };
}

/** 📏️ Lowest and highest present sample in metres, or `null` for a grid without data. */
export function terrainGridRange({ rowsMillimetres, ...grid }: TerrainMeasureGrid): readonly [number, number] | null {
  let [low, high] = [Infinity, -Infinity];
  const rows = rowsMillimetres.length;
  for (let row = 0; row < rows; row += 1) {
    rowsMillimetres[rows - 1 - row]!.forEach((value, column) => {
      if (!terrainNodePresent({ rowsMillimetres, ...grid }, row, column)) return;
      low = Math.min(low, value / 1_000);
      high = Math.max(high, value / 1_000);
    });
  }
  return low <= high ? [low, high] : null;
}
